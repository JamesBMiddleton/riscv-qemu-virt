#![no_std]
#![no_main]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
    }
}

#[riscv_rt::entry]
fn main() -> ! {
    loop {}
}
