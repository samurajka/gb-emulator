pub const WRAM_START: u16   = 0xC000;
pub const WRAM_END: u16     = 0xDFFF;
pub const ECHO_START: u16   = 0xE000;
pub const ECHO_END: u16    = 0xFDFF;

const WRAM_SIZE: usize = (WRAM_END - WRAM_START + 1) as usize;

pub struct WRAM{
    wram: [u8; WRAM_SIZE],
}

impl WRAM{
    pub fn new() -> Self {
        Self { 
            wram: [0; WRAM_SIZE],
        }
    }

    pub fn read_u8(&self, address: u16) -> u8 {
        match address {
            WRAM_START..=WRAM_END => {
                let relative_address = address - WRAM_START;
                self.wram[relative_address as usize]
            },
            ECHO_START..=ECHO_END => {
                let relative_address = address - ECHO_START;
                self.wram[relative_address as usize]
            },
            _ => { unreachable!() }
        }
    }

    pub fn write_u8(&mut self, address: u16, value: u8) {
        match address {
            WRAM_START..=WRAM_END => {
                let relative_address = address - WRAM_START;
                self.wram[relative_address as usize] = value;
            },
            ECHO_START..=ECHO_END => {
                let relative_address = address - ECHO_START;
                self.wram[relative_address as usize] = value;
            },
            _ => { unreachable!() }
        }
    }
}