// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
// ─────────────────────────────────────────────────────────────────────────
// ShivaCore Init — das erste Programm, das nicht im Kernel steckt
//
// Bisher liefen die Ring-3-Prozesse als eingebauter Maschinencode im Kernel:
// kein ELF, keine Datei, nichts, was ein Betriebssystem ausmachen wuerde. Dieses
// Crate ist der Anfang vom Gegenteil: ein eigenstaendiges Programm mit eigenem
// Einstiegspunkt, festem Ladebereich und echtem ELF.
//
// Der Syscall geht ueber int 0x80 und nutzt die ABI aus libshivacore.
// ─────────────────────────────────────────────────────────────────────────

#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;
use core::sync::atomic::{compiler_fence, Ordering};

// Der Allocator liegt in allocator.rs und ist fuer dieses Binary global.
mod allocator;

/// Ein Yield als echter ABI-2.0-Aufruf.
#[inline(always)]
fn syscall_yield() {
    let mut block = [0u64; 7];
    block[0] = libshivacore::SYSCALL_BLOCK_MIN_SIZE as u64;
    block[1] = u64::from(libshivacore::Syscall::Yield.id());

    unsafe {
        core::arch::asm!(
            "int 0x80",
            in("rdi") block.as_ptr(),
            in("rsi") libshivacore::SYSCALL_BLOCK_MIN_SIZE,
            in("rdx") u64::from(libshivacore::ABI_VERSION),
            lateout("rax") _,
            clobber_abi("sysv64"),
            options(nostack)
        );
    }
}

/// Adresse der prozesslokalen Marke im beschreibbaren Stackbereich.
pub const SPACE_MARK: u64 = 0x4B41_4931_5F4D_4152;
pub const SPACE_MARK_ADDR: u64 = 0x7FFE_F100;

/// Freiwilliges Prozessende ueber denselben ABI-Block wie Yield.
#[inline(always)]
fn syscall_exit(code: u64) {
    let mut block = [0u64; 7];
    block[0] = libshivacore::SYSCALL_BLOCK_MIN_SIZE as u64;
    block[1] = u64::from(libshivacore::Syscall::Exit.id());
    block[2] = 0;
    block[3] = code;
    unsafe {
        core::arch::asm!(
            "int 0x80",
            in("rdi") block.as_ptr(),
            in("rsi") libshivacore::SYSCALL_BLOCK_MIN_SIZE,
            in("rdx") u64::from(libshivacore::ABI_VERSION),
            lateout("rax") _,
            clobber_abi("sysv64"),
            options(nostack)
        );
    }
}

const YIELDS_BEFORE_EXIT: u64 = 40;

/// Einstiegspunkt.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // Exercise the real global allocator before the first syscall. This must
    // succeed from the RW data PT_LOAD, never from the RX code mapping.
    let mut allocation_probe = alloc::vec::Vec::new();
    if allocation_probe.try_reserve_exact(64).is_err() {
        loop {
            core::hint::spin_loop();
        }
    }
    allocation_probe.extend_from_slice(b"ShivaCore-init-allocator-probe");
    if allocation_probe.as_slice() != b"ShivaCore-init-allocator-probe" {
        loop {
            core::hint::spin_loop();
        }
    }

    unsafe {
        core::ptr::write_volatile(SPACE_MARK_ADDR as *mut u64, SPACE_MARK);
    }

    let mut yields = 0u64;
    loop {
        syscall_yield();
        compiler_fence(Ordering::SeqCst);
        yields += 1;
        if yields >= YIELDS_BEFORE_EXIT {
            syscall_exit(0);
            loop {
                core::hint::spin_loop();
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
