pub struct Bus {
    ram: [u8; 0x10000],
}

impl Bus {
    pub fn new() -> Self {
        Self {
            ram: [0; 0x10000],
        }
    }

    pub fn read_ram(&self, address: u16) -> u8 {
        self.ram[address as usize]
    }

    pub fn write_ram(&mut self, address: u16, value: u8) {
        self.ram[address as usize] = value;
    }
}