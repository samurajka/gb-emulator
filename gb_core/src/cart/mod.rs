use std::str::from_utf8;

pub const ROM_START: u16 = 0x0000;
pub const ROM_END: u16 = 0x7FFF;

pub const TITLE_START: usize = 0x0134;
pub const TITLE_END: usize = 0x0142;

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

    pub fn get_title(&self) -> &str {
        let data = &self.rom[TITLE_START..TITLE_END];
        from_utf8(data).unwrap().trim_end_matches(char::from(0))
    }
}