use std::{thread, time::Duration};

use embedded_graphics::{pixelcolor::Rgb565, prelude::*};
use embedded_graphics_simulator::{
    sdl2::Keycode, OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window,
};
use screens::Carousel;

fn main() {
    let mut display = SimulatorDisplay::<Rgb565>::new(Size::new(320, 170));
    let settings = OutputSettingsBuilder::new().scale(3).build();
    let mut window = Window::new("digital-hairclip", &settings);
    let mut carousel = Carousel::new();

    loop {
        carousel.tick(&mut display);
        window.update(&display);

        for event in window.events() {
            match event {
                SimulatorEvent::Quit => return,
                SimulatorEvent::KeyDown { keycode, repeat: false, .. } => match keycode {
                    Keycode::Left => carousel.previous(),
                    Keycode::Right => carousel.next(),
                    _ => {}
                },
                _ => {}
            }
        }

        thread::sleep(Duration::from_millis(20));
    }
}

