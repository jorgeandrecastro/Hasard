#![no_std]
#![no_main]

use core::fmt::Write as _;

use hasard_bk7238_hal::gpio::Pin;
use hasard_bk7238_hal::pac;
use hasard_bk7238_hal::uart::{enable_uart1_clocks as uart_clocks, Uart1};
use panic_halt as _;

fn delay_500ms() {
    // Approximate hardware-delay loop; used only for the boot diagnosis.
    for _ in 0..20_000_000 {
        core::hint::spin_loop();
    }
}

#[no_mangle]
pub extern "C" fn main() -> ! {
    let per = unsafe { pac::Peripherals::steal() };

    let mut led = Pin::<6>::new().into_output(false);

    let _tx = Pin::<11>::new().into_uart1_tx();
    let _rx = Pin::<10>::new().into_uart1_rx();
    uart_clocks(&per.icu);
    let mut uart = Uart1::new(per.uart1, 115_200);
    let _ = writeln!(uart, "Hasard BK7238 blink boot");

    let mut high = true;
    loop {
        if high {
            let _ = led.set_high();
        } else {
            let _ = led.set_low();
        }
        high = !high;
        delay_500ms();
    }
}
