#![no_std]
#![no_main]

use core::panic::PanicInfo;

use hasard_cyw43::SpiBusCyw43;
use hasard_cyw43_pio::PioSpi;
use hasard_net_async::driver::Driver;
use hasard_rp::peripherals::PIO0;

fn assert_spi_bus<T: SpiBusCyw43>() {}
fn assert_network_driver<T: Driver>() {}

#[unsafe(no_mangle)]
pub extern "C" fn main() {
    assert_spi_bus::<PioSpi<'static, PIO0, 0>>();
    assert_network_driver::<hasard_cyw43::NetDriver<'static>>();
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {}
}
