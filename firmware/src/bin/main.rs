#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![allow(
    renamed_and_removed_lints,
    reason = "nightly clippy renamed `large_stack_frames` to `large_unopt_stack_frames`; the old name works on both"
)]
#![deny(clippy::large_stack_frames)]

use digital_hairclip::button::Button;
use screens::Carousel;

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use mipidsi::{
    interface::{Generic8BitBus, ParallelInterface},
    models::ST7789,
    options::{ColorInversion, Orientation, Rotation},
    Builder,
};


// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    // generator version: 2.1.0
    // generator parameters: -o esp32s3 -o log -o esp-backtrace

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let p = esp_hal::init(config);

    // Logs on USB-Serial-JTAG. `esp_log::init_uart!` logs on UART0 instead.
    esp_log::init_usb!(p);

    let cfg = OutputConfig::default();
    let mut delay = Delay::new();
    
    let _power = Output::new(p.GPIO15, Level::High, cfg);
    let _backlight = Output::new(p.GPIO38, Level::High, cfg);
    let _cs = Output::new(p.GPIO6, Level::Low, cfg);
    let _rd = Output::new(p.GPIO9, Level::High, cfg);
    
    let dc = Output::new(p.GPIO7, Level::Low, cfg);
    let wr = Output::new(p.GPIO8, Level::Low, cfg);
    let rst = Output::new(p.GPIO5, Level::High, cfg);
    
    let bus = Generic8BitBus::new((
        Output::new(p.GPIO39, Level::Low, cfg),
        Output::new(p.GPIO40, Level::Low, cfg),
        Output::new(p.GPIO41, Level::Low, cfg),
        Output::new(p.GPIO42, Level::Low, cfg),
        Output::new(p.GPIO45, Level::Low, cfg),
        Output::new(p.GPIO46, Level::Low, cfg),
        Output::new(p.GPIO47, Level::Low, cfg),
        Output::new(p.GPIO48, Level::Low, cfg),
    ));

    let mut display = Builder::new(ST7789, ParallelInterface::new(bus, dc, wr))
        .reset_pin(rst)
        .display_size(170, 320)
        .display_offset(35, 0)
        .invert_colors(ColorInversion::Inverted)
        .orientation(Orientation::new().rotate(Rotation::Deg270))
        .init(&mut delay)
        .unwrap();
    
    let input = InputConfig::default().with_pull(Pull::Up);
    let mut left = Button::new(Input::new(p.GPIO0, input));
    let mut right = Button::new(Input::new(p.GPIO14, input));
    let mut carousel = Carousel::new();
    
    loop {
        if left.pressed() {
            carousel.previous();
        }
        if right.pressed() {
            carousel.next();
        }
        carousel.tick(&mut display);
        delay.delay_millis(20);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.3.0/examples
}
