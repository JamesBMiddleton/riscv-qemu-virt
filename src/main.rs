#![no_std]
#![no_main]

// `cargo build && qemu-system-riscv64 -machine virt -m 512M -nographic -bios none -kernel target/riscv64gc-unknown-none-elf/debug/demo`

// Address can be found for serial0/Uart0 by dumping device tree blob
// `qemu-system-riscv64 -machine virt,dumpdtb=qemu.dtb -nographic && dtc -I dtb -O dts qemu.dtb | cat && rm qemu.dtb`
const UART_0 : *mut u8 = 0x1000_0000 as *mut u8;

fn uart_write(s: &str) {
    for byte in s.bytes() {
        unsafe { core::ptr::write_volatile(UART_0, byte); }
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    loop {
        uart_write("Hello, World!\n");
    }
}
