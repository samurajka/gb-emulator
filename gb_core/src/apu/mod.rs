pub const ARAM_START: u16 = 0xFF10;
pub const ARAM_END: u16 = 0xFF3F;
const ARAM_SIZE: usize = (ARAM_END - ARAM_START + 1) as usize;

pub struct Apu {
    ram: [u8; ARAM_SIZE],
}

impl Apu {
    pub fn new() -> Self {
        Self {
            ram: [0; ARAM_SIZE],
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