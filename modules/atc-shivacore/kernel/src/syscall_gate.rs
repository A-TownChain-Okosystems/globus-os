// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
//! Syscall-Gate — der einzige Uebergang von Userspace in den Kernel.
//!
//! Vorher stand in `interrupts.rs` am Vektor 0x80 nur eine serielle Debug-Zeile:
//! der `SyscallDispatcher` war zwar vorhanden und getestet, aber von keinem
//! Interrupt-Pfad erreichbar. Dieses Modul ist die fehlende Klammer: es haelt
//! Dispatcher und Capability-Tabelle zusammen und ist die einzige Stelle, die
//! ein Gate aufruft.
//!
//! Der Zustand liegt bewusst hier (nicht in der Bin), damit die Verdrahtung
//! testbar bleibt — die Bin haelt nur eine `Mutex<Option<SyscallGate>>`.

use alloc::sync::Arc;

use crate::ats1000::Pid;
use crate::cap_authority::CapabilityAuthority;
use crate::capability::{CapId, ResourceType, Rights};
use crate::input_queue::InputQueue;
use crate::security::{AuditResult, record, set_audit_clock};
use crate::syscall::{SyscallDispatcher, SyscallRequest, SyscallResponse};

/// Dispatcher + Capability-Tabelle als eine Einheit.
pub struct SyscallGate {
    dispatcher: SyscallDispatcher,
    /// Die zentrale Authority. Das Gate haelt keine eigene Tabelle mehr; im
    /// laufenden Kernel zeigt dieser Arc auf dieselbe Instanz wie
    /// `ProcessManager` und `Vfs`.
    authority: Arc<CapabilityAuthority>,
}

impl Default for SyscallGate {
    fn default() -> Self {
        Self::new()
    }
}

impl SyscallGate {
    /// Ein Gate mit eigener Authority — fuer Unit-Tests, die isoliert bleiben
    /// muessen. Der laufende Kernel nimmt `with_authority`.
    pub fn new() -> Self {
        Self::with_authority(CapabilityAuthority::new_shared())
    }

    /// Ein Gate auf einer vorhandenen Authority. Damit entscheidet im Kernel
    /// genau eine Tabelle ueber Syscall-Rechte.
    pub fn with_authority(authority: Arc<CapabilityAuthority>) -> Self {
        Self {
            dispatcher: SyscallDispatcher::new(),
            authority,
        }
    }

    /// Die geteilte Authority dieses Gates.
    pub fn authority(&self) -> &Arc<CapabilityAuthority> {
        &self.authority
    }

    /// Stable identity of the shared kernel authority used by this gate.
    pub fn authority_identity(&self) -> usize {
        self.authority.identity()
    }

    /// Ein Syscall vom Userspace: Dispatch inkl. Capability-Pruefung.
    pub fn handle(&mut self, pid: Pid, request: SyscallRequest) -> SyscallResponse {
        // Der Takt, mit dem Audit-Eintraege versehen werden, kommt aus der
        // einzigen Zeitquelle des Kernels (Timer-Ticks).
        set_audit_clock(self.dispatcher.ticks());
        let syscall_id = request.syscall_id;
        let response = self.dispatcher.dispatch(pid, request, &self.authority);
        // Autorisierungsfehler sind sicherheitsrelevant: ein Prozess hat ein
        // Recht beansprucht, das ihm nicht gehoert.
        if matches!(
            response.error,
            Some(libshivacore::AbiError::PermissionDenied)
        ) {
            record(
                "syscall-gate",
                "authorization.denied",
                &alloc::format!("pid={:?} syscall_id={}", pid, syscall_id),
                AuditResult::Denied,
            );
        }
        response
    }

    /// Gibt einem Prozess das Leserecht auf einen Kanal. Fuer den
    /// Kernel-Eingabekanal ist das der einzige Weg, an Tastenereignisse zu
    /// kommen; ohne Cap beantwortet der Syscall nur "kein Transport".
    pub fn grant_channel_read(
        &mut self,
        pid: Pid,
        channel: u64,
    ) -> Result<CapId, crate::capability::CapabilityError> {
        // Capability zuerst vergeben. Schlaegt die Registry-Anbindung fehl,
        // wird das Recht widerrufen, damit kein verwaistes Cap verbleibt.
        let cap = self
            .authority
            .create(pid, ResourceType::IpcChannel, channel, Rights::READ)?;
        if !crate::ipc_lifecycle::CHANNELS.lock().attach(channel, pid) {
            self.authority.revoke(cap);
            return Err(crate::capability::CapabilityError::NotFound);
        }
        Ok(cap)
    }

    /// Widerruft alle Capabilities eines Prozesses am Gate.
    pub fn revoke_all_for(&mut self, pid: Pid) -> usize {
        self.authority.revoke_all_for(pid)
    }

    /// Anzahl der Capabilities eines Prozesses am Gate.
    pub fn cap_count_for(&self, pid: Pid) -> usize {
        self.authority.count_for(pid)
    }

    /// Ein Hardware-Tick (Timer-IRQ) — die einzige Quelle fuer MonotonicTime.
    pub fn on_tick(&mut self) {
        self.dispatcher.on_tick();
    }

    /// Anzahl der bisher verarbeiteten Timer-Ticks.
    pub fn ticks(&self) -> u64 {
        self.dispatcher.ticks()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{ResourceType, Rights};
    use libshivacore::{AbiError, CapabilityHandle, Syscall};

    fn pid(n: u32) -> Pid {
        Pid(n)
    }

    fn request(syscall: Syscall) -> SyscallRequest {
        SyscallRequest {
            abi_version: libshivacore::ABI_VERSION,
            syscall_id: syscall.id(),
            capability: None,
            arg0: 0,
            arg1: 0,
            buffer_ptr: 0,
            buffer_len: 0,
        }
    }

    #[test]
    fn gate_uses_the_injected_kernel_authority_without_creating_a_second_table() {
        let authority = CapabilityAuthority::new_shared();
        let mut gate = SyscallGate::with_authority(authority.clone());
        let cap = authority
            .create(pid(21), ResourceType::IpcChannel, 0xA11, Rights::WRITE)
            .expect("shared authority capability");
        assert_eq!(gate.authority_identity(), authority.identity());
        assert!(Arc::ptr_eq(gate.authority(), &authority));
        assert_eq!(gate.cap_count_for(pid(21)), 1);
        assert!(authority.check_handle(
            pid(21),
            cap,
            ResourceType::IpcChannel,
            0xA11,
            Rights::WRITE
        ));
    }

    #[test]
    fn gate_dispatches_yield_for_any_pid() {
        let mut gate = SyscallGate::new();
        let r = gate.handle(pid(7), request(Syscall::Yield));
        assert_eq!(r.error, None);
    }

    #[test]
    fn gate_enforces_capability_ownership() {
        let _kanal = crate::ipc_lifecycle::CHANNELS_TEST_LOCK.lock();
        crate::ipc_lifecycle::reset_channels_for_tests();
        let mut gate = SyscallGate::new();
        let cap = gate
            .authority()
            .create(pid(1), ResourceType::IpcChannel, 5, Rights::WRITE)
            .expect("test capability creation");
        // Der Kanal muss in der Registry existieren: das Recht oeffnet ihn nicht.
        crate::ipc_lifecycle::CHANNELS.lock().open(5, pid(1));
        let req = SyscallRequest {
            capability: Some(CapabilityHandle(cap.0)),
            arg0: 5,
            ..request(Syscall::IpcSend)
        };
        assert_eq!(gate.handle(pid(1), req).error, None);
        assert_eq!(
            gate.handle(pid(2), req).error,
            Some(AbiError::PermissionDenied)
        );
    }

    #[test]
    fn gate_close_revokes_through_the_table() {
        let mut gate = SyscallGate::new();
        let cap = gate
            .authority()
            .create(pid(1), ResourceType::Memory, 0x1000, Rights::READ)
            .expect("test capability creation");
        let req = SyscallRequest {
            capability: Some(CapabilityHandle(cap.0)),
            ..request(Syscall::HandleClose)
        };
        assert_eq!(gate.handle(pid(1), req).value, 1);
        assert_eq!(gate.cap_count_for(pid(1)), 0);
    }

    #[test]
    fn gate_time_only_moves_with_ticks() {
        let mut gate = SyscallGate::new();
        let a = gate.handle(pid(1), request(Syscall::MonotonicTime)).value;
        gate.on_tick();
        gate.on_tick();
        let b = gate.handle(pid(1), request(Syscall::MonotonicTime)).value;
        assert_eq!(b, a + 2, "zwei Ticks, zwei Schritte");
    }

    #[test]
    fn gate_rejects_unknown_syscall() {
        let mut gate = SyscallGate::new();
        let req = SyscallRequest {
            syscall_id: 0xbeef,
            ..request(Syscall::Yield)
        };
        assert_eq!(
            gate.handle(pid(1), req).error,
            Some(AbiError::InvalidSyscall)
        );
    }

    #[test]
    fn gate_records_capability_events_in_audit_log() {
        let _kanal = crate::ipc_lifecycle::CHANNELS_TEST_LOCK.lock();
        crate::ipc_lifecycle::reset_channels_for_tests();
        let mut gate = SyscallGate::new();
        let before = crate::security::recorded_events();
        let result = gate.grant_channel_read(pid(11), 0x1234);
        assert_eq!(
            result,
            Err(crate::capability::CapabilityError::NotFound),
            "missing channel must reject and roll back the capability"
        );
        let revoked = gate.revoke_all_for(pid(11));
        assert_eq!(revoked, 0, "rolled-back capability must not remain");
        assert!(crate::security::recorded_events() >= before + 2);
        let entries = crate::security::KERNEL_AUDIT.entries();
        let actions: alloc::vec::Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
        assert!(actions.contains(&"capability.create"));
        assert!(actions.contains(&"capability.revoke"));
        assert!(crate::security::audit_chain_intact());
    }

    #[test]
    fn gate_records_authorization_denials() {
        let mut gate = SyscallGate::new();
        let cap = gate
            .authority()
            .create(pid(12), ResourceType::IpcChannel, 3, Rights::READ)
            .expect("test capability creation");
        let req = SyscallRequest {
            capability: Some(CapabilityHandle(cap.0)),
            arg0: 3,
            ..request(Syscall::IpcSend)
        };
        let before = crate::security::recorded_events();
        assert_eq!(
            gate.handle(pid(13), req).error,
            Some(AbiError::PermissionDenied)
        );
        assert!(crate::security::recorded_events() > before);
        assert!(
            crate::security::KERNEL_AUDIT
                .entries()
                .iter()
                .any(|e| e.action == "authorization.denied"
                    && e.result == crate::security::AuditResult::Denied)
        );
    }
}
