use crate::cart::{Cart, ROM_START, ROM_END};

pub struct Bus {
    ram: [u8; 0x8000],
    rom: Cart,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            ram: [0; 0x8000],
            rom: Cart::new(),
        }
    }

    pub fn read_ram(&self, address: u16) -> u8 {
        match address {
            ROM_START..=ROM_END => {
                self.rom.read_cart(address)
            },
            _ => {
                let offset = address - ROM_END - 1;
                self.ram[offset as usize]
            }
        }
    }

    pub fn write_ram(&mut self, address: u16, value: u8) {
        match address {
            ROM_START..=ROM_END => {
                self.rom.write_cart(address, value);
            },
            _ => {
                let offset = address - ROM_END - 1;
                self.ram[offset as usize] = value;
            }
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom.load_cart(data);
    }
}