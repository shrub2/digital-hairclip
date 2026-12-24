use esp_hal::gpio::Input;

pub struct Button<'d> {
    pin: Input<'d>,
    was_down: bool,
}

impl<'d> Button<'d> {
    pub fn new(pin: Input<'d>) -> Self {
        Self { pin, was_down: false }
    }

    /// True only on the pass where the button goes down.
    pub fn pressed(&mut self) -> bool {
        let down = self.pin.is_low();
        let pressed = down && !self.was_down;
        self.was_down = down;
        pressed
    }
}

