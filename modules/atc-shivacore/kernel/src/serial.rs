// Copyright (c) 2026 Michael Wroblewski / ShivaCore / A-TownChain-Okosystems. All Rights Reserved.
// ShivaCore — Serielle Debug-Konsole (QEMU: -serial stdio)
// Wird für automatisierte Boot-Tests genutzt, bevor Tastatur/GUI existieren.

use lazy_static::lazy_static;
use spin::Mutex;
use uart_16550::{Config, Uart16550Tty, backend::PioBackend};

lazy_static! {
    /// COM1 als serielle Debug-Konsole; die Sperre macht die Ausgabe aus mehreren Kontexten vertraeglich.
    pub static ref SERIAL1: Mutex<Uart16550Tty<PioBackend>> = {
        // SAFETY: COM1 (0x3F8) is the standard x86 PC serial port and is exclusively
        // owned by the kernel while this device instance is alive.
        let serial_port = unsafe {
            Uart16550Tty::new_port(0x3F8, Config::default())
        }
        .expect("COM1 UART initialization failed");
        Mutex::new(serial_port)
    };
}

/// Gibt Text auf COM1 aus und sperrt dafuer kurz die Unterbrechungen.
#[doc(hidden)]
pub fn _print(args: ::core::fmt::Arguments) {
    use core::fmt::Write;
    use x86_64::instructions::interrupts;

    interrupts::without_interrupts(|| {
        SERIAL1
            .lock()
            .write_fmt(args)
            .expect("Serieller Ausgabe-Fehler");
        // Zweite Senke: derselbe Text auf den Bildschirm, damit ein
        // Hardware-Fehlschlag nicht nur "schwarzer Bildschirm" ist.
        crate::framebuffer::_print(args);
    });
}

// Die doppelten Klammern sind Absicht: der Rumpf ist damit ein Block, und ein
// Block ist ein Ausdruck. Mit nur einer Klammer endet die Expansion auf einem
// Semikolon, und `serial_println!` laesst sich ueberall dort nicht verwenden,
// wo ein Wert erwartet wird — in Match-Armen, `map`-Closures, `if`-Zweigen.
// Diese Falle hat in diesem Projekt schon dreimal einen Build gekostet; sie
// gehoert an die Definition, nicht an jede Aufrufstelle.
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {{
        $crate::serial::_print(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! serial_println {
    () => ($crate::serial_print!("\n"));
    ($fmt:expr) => ($crate::serial_print!(concat!($fmt, "\n")));
    ($fmt:expr, $($arg:tt)*) => ($crate::serial_print!(
        concat!($fmt, "\n"), $($arg)*));
}

/// Allocation-free, lock-free emergency output for the kernel panic path.
///
/// Reinitializes COM1 and polls the transmitter directly. A bounded wait keeps
/// a failed UART from trapping the CPU inside the panic handler.
pub fn panic_print(args: core::fmt::Arguments<'_>) {
    use core::fmt::Write;

    struct PanicUart;

    impl Write for PanicUart {
        fn write_str(&mut self, value: &str) -> core::fmt::Result {
            for byte in value.bytes() {
                let mut status = x86_64::instructions::port::Port::<u8>::new(0x3FD);
                let mut data = x86_64::instructions::port::Port::<u8>::new(0x3F8);
                let mut spins = 0usize;
                loop {
                    // SAFETY: COM1 line-status register is at I/O port 0x3FD.
                    let ready = unsafe { status.read() } & 0x20 != 0;
                    if ready {
                        // SAFETY: COM1 transmit holding register is at I/O port 0x3F8.
                        unsafe { data.write(byte) };
                        break;
                    }
                    spins += 1;
                    if spins >= 100_000 {
                        break;
                    }
                    core::hint::spin_loop();
                }
            }
            Ok(())
        }
    }

    // SAFETY: COM1 is the kernel's reserved emergency diagnostic UART.
    // Reinitialization avoids depending on a possibly-held SERIAL1 lock.
    unsafe {
        let mut ier = x86_64::instructions::port::Port::<u8>::new(0x3F9);
        let mut lcr = x86_64::instructions::port::Port::<u8>::new(0x3FB);
        let mut data = x86_64::instructions::port::Port::<u8>::new(0x3F8);
        let mut fcr = x86_64::instructions::port::Port::<u8>::new(0x3FA);
        let mut mcr = x86_64::instructions::port::Port::<u8>::new(0x3FC);
        ier.write(0x00);
        lcr.write(0x80);
        data.write(0x01);
        ier.write(0x00);
        lcr.write(0x03);
        fcr.write(0xC7);
        mcr.write(0x0B);
    }

    let _ = PanicUart.write_fmt(args);
}
