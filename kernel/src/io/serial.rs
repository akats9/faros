//! Serial input and output

use core::fmt::Write;

use crate::arch::aarch64::mm::hhdm_offset;

// TODO: get uart base from dtb
// TODO: extract PL011 specific code into separate module

const UART_DR: isize = 0x00;
const UART_FR: isize = 0x18;
const UART_IMSC: isize = 0x38;
const UART_ICR: isize = 0x44;

const UART_FR_TXFF: u8 = 1 << 5; // Transmit FIFO full
const UART_RXIM: u8 = 1 << 4;
const UART_RTIM: u8 = 1 << 6;

pub unsafe fn uart_enable_rxim() {
    let uart = (0x0900_0000 + hhdm_offset()) as *mut u8;
    (*((uart as isize+UART_IMSC) as *mut usize)) |= UART_RXIM as usize | UART_RTIM as usize;
}

/// Write a single byte to the UART
pub fn uart_write_byte(byte: u8) {
    let uart = (0x0900_0000 + hhdm_offset()) as *mut u8;
    unsafe {
        // Wait until transmit FIFO is not full
        while (uart.offset(UART_FR).read_volatile() & UART_FR_TXFF) != 0 {
            core::hint::spin_loop();
        }
        // Write byte to data register
        uart.offset(UART_DR).write_volatile(byte);
    }
}

/// UART writer struct that implements Write trait
pub struct UartWriter;

impl Write for UartWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for byte in s.bytes() {
            uart_write_byte(byte);
        }
        Ok(())
    }
}

/// Print formatted string to UART without newline
#[macro_export]
#[macro_use]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        {
            use core::fmt::Write;
            let mut writer = $crate::UartWriter;
            write!(writer, $($arg)*).ok();
        }
    };
}

/// Print formatted string to UART with newline
#[macro_export]
#[macro_use]
macro_rules! serial_println {
    () => {
        $crate::serial_print!("\n")
    };
    ($($arg:tt)*) => {
        {
            use core::fmt::Write;
            let mut writer = $crate::UartWriter;
            writeln!(writer, $($arg)*).ok();
        }
    };
}

/// Print formatted string to UART with newline and prefix
#[macro_export]
#[macro_use]
macro_rules! serial_println_prefixed {
    () => {
        $crate::serial_print!("\n")
    };
    ($prefix:expr => $($arg:tt)*) => {
        {
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", $prefix);
            write!(writer, "{}", prefixed).ok();
            writeln!(writer, $($arg)*).ok();
        }
    };
    ($fmt:expr, $($arg:expr),*) => {
        {
            let formatted = ::alloc::format!($fmt, $($arg),*);
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            writeln!(writer, "{formatted}").ok();
        }
    };
    ($fmt:expr) => {
        {
            let formatted = ::alloc::format!($fmt);
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            writeln!(writer, "{formatted}").ok();
        }
    };
    ($fmt:expr, $($arg:expr),* ; color: $color:expr) => {
        {
            let formatted = ::alloc::format!($fmt, $($arg),*);
            let color_pre = match $color {
                "red" => {"\x1b[0;31m"},
                "green" => {"\x1b[0;32m"},
                "yellow" => {"\x1b[0;33m"},
                "rb" => {"\x1b[1;31m"},
                "gb" => {"\x1b[1;32m"},
                "yb" => {"\x1b[1;33m"},
            };
            let color_post = "\x1b[0m"
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            write!(writer, color_pre).ok();
            write!(writer, formatted).ok();
            writeln!(writer, color_post);
        }
    };
    ($fmt:expr ; color: $color:expr) => {
        {
            let formatted = alloc::format!($fmt, );
            let color_pre = match $color {
                "red" => {"\x1b[0;31m"},
                "green" => {"\x1b[0;32m"},
                "yellow" => {"\x1b[0;33m"},
                "rb" => {"\x1b[1;31m"},
                "gb" => {"\x1b[1;32m"},
                "yb" => {"\x1b[1;33m"},
                _ => {""},
            };
            let color_post = "\x1b[0m";
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            write!(writer, "{}", color_pre).ok();
            write!(writer, "{}", formatted).ok();
            writeln!(writer, "{}", color_post);
        }
    };
    ($fmt:expr ; color: $color:literal) => {
        {
            let formatted = ::alloc::format!($fmt, );
            let color_pre = match $color {
                1 => {"\x1b[0;31m"},
                2 => {"\x1b[0;32m"},
                3 => {"\x1b[0;33m"},
                10 => {"\x1b[1;31m"},
                20 => {"\x1b[1;32m"},
                30 => {"\x1b[1;33m"},
                _ => {""},
            };
            let color_post = "\x1b[0m";
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            write!(writer, "{color_pre}").ok();
            write!(writer, "{formatted}").ok();
            writeln!(writer, "{color_post}");
        }
    };
    ($fmt:expr, $($arg:expr),* ; color: $color:literal) => {
        {
            let formatted = ::alloc::format!($fmt, $($arg),*);
            let color_pre = match $color {
                1 => {"\x1b[0;31m"},
                2 => {"\x1b[0;32m"},
                3 => {"\x1b[0;33m"},
                10 => {"\x1b[1;31m"},
                20 => {"\x1b[1;32m"},
                30 => {"\x1b[1;33m"},
                _ => {""},
            };
            let color_post = "\x1b[0m";
            use core::fmt::Write;
            use alloc::format;
            let mut writer = $crate::UartWriter;
            let prefixed = format!("[{:^11}] ", module_path!().split("::").last().unwrap_or("unknown").to_uppercase());
            write!(writer, "{}", prefixed).ok();
            write!(writer, "{color_pre}").ok();
            write!(writer, "{formatted}").ok();
            writeln!(writer, "{color_post}");
        }
    };
}

/// Print formatted debug string to UART with colored output and DEBUG prefix
#[macro_export]
#[macro_use]
macro_rules! dbg {
    () => {
        {
            use core::fmt::Write;
            let mut writer = $crate::UartWriter;
            write!(writer, "[   DEBUG   ] \x1b[0;33m\x1b[0m\n").ok();
        }
    };
    ($($arg:tt)*) => {
        {
            use core::fmt::Write;
            let mut writer = $crate::UartWriter;
            write!(writer, "[   DEBUG   ] \x1b[0;33m").ok();
            write!(writer, $($arg)*).ok();
            write!(writer, "\x1b[0m\n").ok();
        }
    };
}
