mod square_channel;

use square_channel::*;

pub const ARAM_START: u16 = 0xFF10;
pub const ARAM_END: u16 = 0xFF3F;
const ARAM_SIZE: usize = (ARAM_END - ARAM_START + 1) as usize;

const CHAN1_START: u16 = 0xFF10;
const CHAN1_END: u16 = 0xFF14;

const CHAN2_START: u16 = 0xFF15;
const CHAN2_END: u16 = 0xFF19;

pub struct Apu {
    ram: [u8; ARAM_SIZE],
    channel1: SquareChannel,
    channel2: SquareChannel,
}

impl Apu {
    pub fn new() -> Self {
        Self {
            ram: [0; ARAM_SIZE],
            channel1: SquareChannel::new(CHAN1_START),
            channel2: SquareChannel::new(CHAN2_START),
        }
    }

    pub fn update(&mut self, cycles: u8) {

    }

    pub fn read_u8(&self, address: u16) -> u8 {
        let relative_address = address - ARAM_START;
        self.ram[relative_address as usize]
    }

    pub fn write_u8(&mut self, address: u16, value: u8) {
        let relative_address = address - ARAM_START;
        self.ram[relative_address as usize] = value;
    }
}