use core::fmt::{self, Write};

unsafe extern "sysv64" {
    pub fn com1_putchar(char: u8);
    pub fn com2_putchar(char: u8);
}

struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            unsafe {
                if byte == b'\n' {
                    com1_putchar(b'\r');
                    com2_putchar(b'\r');
                }
                com1_putchar(byte);
                com2_putchar(byte);
            }
        }
        Ok(())
    }
}

pub fn printk(args: fmt::Arguments) {
    SerialWriter.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {
        $crate::printk(format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! kprintln {
    () => {
        $crate::serial::printk(format_args!("\n"))
    };
    ($($arg:tt)*) => {
        $crate::serial::printk(format_args!("{}\n", format_args!($($arg)*)))
    };
}
