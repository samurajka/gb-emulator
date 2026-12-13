use crate::utils::*;
use crate::timer::*;

pub const IO_START: u16 = 0xFF00;
pub const IO_END: u16 = 0xFF3F;

const JOYPAD_ADDRESS: u16 = 0xFF00;
const IO_SIZE: usize = (IO_END - IO_START + 1) as usize;

const FACE_SELECT_BIT: u8 = 5;
const DPAD_SELECT_BIT: u8 = 4;

pub enum Button {
    A       = 0,
    B       = 1,
    Select  = 2,
    Start   = 3,
    Right   = 4,
    Left    = 5,
    Up      = 6,
    Down    = 7,
}

const DPAD_BUTTONS: [Button; 4] = [
    Button::Right, Button::Left, Button::Up, Button::Down,
];

const FACE_BUTTONS: [Button; 4] = [
    Button::A, Button::B, Button::Select, Button::Start,
];

pub struct IO {
    buttons: [bool; 8],
    dpad_selected: bool,
    face_selected: bool,
    ram: [u8; IO_SIZE],
    timer: Timer,
}

impl IO {
    pub fn new() -> Self {
        Self {
            buttons: [false; 8],
            dpad_selected: false,
            face_selected: false,
            ram: [0; IO_SIZE],
            timer: Timer::new(),
        }
    }

    pub fn update_timer(&mut self, m_cycles: u8) -> bool {
        self.timer.tick(m_cycles)
    }

    pub fn read_u8(&self, address: u16) -> u8 {
        match address {
            DIV..=TAC => {
                self.timer.read_timer(address)
            },
            JOYPAD_ADDRESS => {
                self.read_joypad()
            },
            _ => {
                let relative_address = address - IO_START;
                self.ram[relative_address as usize]
            }
        }
    }

    pub fn read_joypad(&self) -> u8 {
        if self.face_selected == self.dpad_selected {
            return 0;
        }

        let mut result = 0;
        if self.dpad_selected {
            for button in DPAD_BUTTONS {
                let index = button as usize;
                let mask = (if self.buttons[index] { 0 } else { 1 }) << (index - 4);
                result |= mask;
            }
        } else {
            for button in FACE_BUTTONS {
                let index = button as usize;
                let mask = (if self.buttons[index] { 0 } else { 1 }) << index;
                result |= mask;
            }
        }

        result
    }

    pub fn set_button(&mut self, button: Button, pressed: bool) {
        self.buttons[button as usize] = pressed;
    }

    pub fn write_u8(&mut self, address: u16, value: u8) {
        match address {
            DIV..=TAC => {
                self.timer.write_timer(address, value);
            },
            JOYPAD_ADDRESS => {
                self.face_selected = !value.get_bit(FACE_SELECT_BIT);
                self.dpad_selected = !value.get_bit(DPAD_SELECT_BIT);
            },
            _ => {
                let relative_address = address - IO_START;
                self.ram[relative_address as usize] = value;
            }
        }
    }
}