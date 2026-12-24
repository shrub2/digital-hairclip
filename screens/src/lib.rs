#![no_std]
use embedded_graphics::{pixelcolor::{Rgb565, WebColors}, prelude::*};
use u8g2_fonts::{fonts, types::{FontColor, VerticalPosition}, FontRenderer};

const FONT: FontRenderer = FontRenderer::new::<fonts::u8g2_font_spleen32x64_mr>();

pub struct Screen {
    message: &'static str,
    fg: Rgb565,
    bg: Rgb565,
}

pub const SCREENS: &[Screen] = &[
    Screen { 
        message: "Happy :> ",
        fg: Rgb565::BLACK,
        bg: Rgb565::CSS_LIME_GREEN
    },
    Screen { 
        message: "Hangry :< ",
        fg: Rgb565::BLACK,
        bg: Rgb565::CSS_HOT_PINK
    },
    Screen { 
        message: "Sleepy -_- ",
        fg: Rgb565::BLACK,
        bg: Rgb565::CSS_LIGHT_SKY_BLUE
    },
];

pub struct Carousel {
    index: usize,
    x: i32,
    changed: bool,
}

impl Carousel {
    pub fn new() -> Self {
        Self { index: 0, x: 320, changed: true }
    }

    pub fn next(&mut self) {
        self.show((self.index + 1) % SCREENS.len());
    }

    pub fn previous(&mut self) {
        self.show((self.index + SCREENS.len() - 1) % SCREENS.len());
    }

    fn show(&mut self, index: usize) {
        *self = Self { index, x: 320, changed: true };
    }

    pub fn tick<D>(&mut self, display: &mut D)
    where
        D: DrawTarget<Color = Rgb565>,
        D::Error: core::fmt::Debug,
    {
        let screen = &SCREENS[self.index];

        if self.changed {
            display.clear(screen.bg).unwrap();
            self.changed = false;
        }

        let colors = FontColor::WithBackground { fg: screen.fg, bg: screen.bg };
        let dims = FONT
            .render(screen.message, Point::new(self.x, 85), VerticalPosition::Center, colors, display)
            .unwrap();

        self.x -= 3;
        if self.x < -dims.advance.x {
            self.x = 320;
        }
    }
}

