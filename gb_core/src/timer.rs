use crate::utils::BitOperations;

pub const DIV: u16      = 0xFF04;
pub const TIMA: u16     = 0xFF05;
pub const TMA: u16      = 0xFF06;
pub const TAC: u16      = 0xFF07;

const TIMA_COOLDOWN_OVERFLOW: u8 = 4;
const TAC_ENABLE_BIT: u8 = 2;

pub struct Timer {
    div: u16,
    tima: u8,
    tma: u8,
    tac: u8,
    tima_cooldown: u8,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            div: 0,
            tima: 0,
            tma: 0,
            tac: 0,
            tima_cooldown: 0,
        }
    }

    pub fn read_timer(&self, address: u16) -> u8 {
        match address {
            DIV => ((self.div & 0xFF00) >> 8) as u8,
            TIMA => self.tima,
            TMA => self.tma,
            TAC => self.tac,
            _ => unreachable!("Trying to read a non Timer register via the read_timer function")
        }
    }

    pub fn write_timer(&mut self, address: u16, value: u8) {
        match address {
            DIV => {
                self.div = 0;
            },
            TIMA => {
                self.tima = value;
                self.tima_cooldown = 0;
            },
            TMA => {
                self.tma = value;
            },
            TAC => {
                self.tac = value;
            },
            _ => unreachable!("Trying to write to a non Timer register via the write_timer function")
        }
    }

    pub fn tick(&mut self, m_cycles: u8) -> bool {
        let mut interupt = false;
        let t_cycles = 4 * m_cycles;
        for _ in 0..t_cycles {
            let old_bit = self.tima_status();
            self.div = self.div.wrapping_add(1);
            let new_bit = self.tima_status();
            let enabled = self.tac.get_bit(TAC_ENABLE_BIT);

            if self.tima_cooldown != 0 {
                self.tima_cooldown -= 1;
                if self.tima_cooldown == 0 {
                    self.tima = self.tma;
                    interupt = true;
                }
            } else if enabled & old_bit & !new_bit {
                let (new_tima, overflow) = self.tima.overflowing_add(1);
                self.tima = new_tima;
                if overflow {
                    self.tima_cooldown = TIMA_COOLDOWN_OVERFLOW;
                }
            }
        }
        interupt
    }

    fn get_tima_period(&self) -> u16 {
        match self.tac & 0b11 {
            0b00 => 1 << 9,
            0b01 => 1 << 3,
            0b10 => 1 << 5,
            0b11 => 1 << 7,
            _ => unreachable!()
        }
    }

    fn tima_status(&self) -> bool {
        (self.div as u16 & self.get_tima_period()) != 0
    }
}
