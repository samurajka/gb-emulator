pub const ROM_START: u16 = 0x0000;
pub const ROM_END: u16 = 0x7FFF;

pub struct Cart {
    rom: Vec<u8>,
}

impl Cart {
    pub fn new() -> Self {
        Self {
            rom: Vec::new(),
        }
    }

    pub fn load_cart(&mut self, rom: &[u8]) {
        self.rom = rom.to_vec();
    }

    pub fn read_cart(&self, address: u16) -> u8 {
        // todo bank swithicng
        self.rom[address as usize]
    }

    pub fn write_cart(&mut self, address: u16, value: u8) {
        
    }
}