use crate::utils::*;

const NRX0: u16 = 0;
const NRX1: u16 = 1;
const NRX2: u16 = 2;
const NRX3: u16 = 3;
const NRX4: u16 = 4;

const DATA_LEN: usize = (NRX4 - NRX0 + 1) as usize;

const NRX4_PERIOD_MASK: u16 = 0x7;

const MAX_PERIOD: u16 = 2048;

const DUTY_BITS: [u8; 4] = [
    0b1000_0000,  // 12.5% 
    0b1000_0001,  // 25%
    0b1110_0001,  // 50%
    0b0111_1110   // 75%
];

const NRX1_DUTY_MASK: u8 = 0xC0;
const NRX1_LEN_MASK: u8 = 0x3F;
const NRX2_VOLUME_MASK: u8 = 0xF0;
const NRX2_ENVELOPE_PACE_MASK: u8 = 0x7;
const nXR2_ENVELOPE_DIRECTION_BIT: u8 = 3;
const NRX4_LEN_ENABLE_BIT: u8 = 6;
const NRX4_TRIGGER_BIT: u8 = 7;

const MAX_LENGTH: u8 = 64;

#[derive(Copy, Clone)]
pub struct SquareChannel{
    base: u16,
    data: [u8; DATA_LEN],
    enabled: bool,
    period_timer: u16,
    period: u16,
    duty_pos: u8,
    length_timer: u8,
    envelope_timer: u8,
    volume: u8,
}

impl SquareChannel {
    pub fn new(base: u16) -> Self {
        Self {
            base,
            data: [0; DATA_LEN],
            enabled: false,
            period_timer: MAX_PERIOD,
            period: 0,
            duty_pos: 0,
            length_timer: 0,
            envelope_timer: 0,
            volume: 0,
        }
    }

    pub fn read(&self, address: u16) -> u8 {
        let relative_address = address - self.base;
        self.data[relative_address as usize]
    }

    pub fn write(&mut self, address: u16, value: u8) {
        let relative_address = address - self.base;
        self.data[relative_address as usize] = value;
        match relative_address {
            NRX1 => {
                self.length_timer = MAX_LENGTH - (value & NRX1_LEN_MASK);
            },
            NRX3 => {
                self.set_period();
            },
            NRX4 => {
                self.set_period();
                if value.get_bit(NRX4_TRIGGER_BIT) {
                    self.trigger();
                }
            },
            _ => {}
        }
    }

    pub fn update_period(&mut self) {
        self.period_timer -= 1;
        if self.period_timer == 0{
            self.period_timer = MAX_PERIOD - self.period;
            self.duty_pos = (self.duty_pos + 1) % 8;
        }
    }

    pub fn set_period(&mut self) {
        self.period = ((self.data[NRX4 as usize] as u16 & NRX4_PERIOD_MASK) << 8) | self.data[NRX3 as usize] as u16;
    }

    pub fn get_sample(&self) -> f32 {
        if !self.enabled {
            return 0.0;
        }

        let duty_pattern = (self.data[NRX1 as usize] & NRX1_DUTY_MASK) >> 6;
        let digital = if DUTY_BITS[duty_pattern as usize].get_bit(self.duty_pos) { self.volume } else { 0 };
        (digital as f32 / 7.5) - 1.0
    }

    pub fn update_length(&mut self) {
        if self.data[NRX4 as usize].get_bit(NRX4_LEN_ENABLE_BIT){
            if self.length_timer > 0 {
                self.length_timer -= 1;
                if self.length_timer == 0 {
                    self.enabled = false;
                }
            }
        }
    }

    fn trigger(&mut self){
        self.enabled = true;
        if self.length_timer == 0 {
            self.length_timer = MAX_LENGTH;
        }
        self.period_timer = MAX_PERIOD - self.period;
        self.envelope_timer = self.data[NRX2 as usize] & NRX2_ENVELOPE_PACE_MASK;
        self.volume = (self.data[NRX2 as usize] & NRX2_VOLUME_MASK) >> 4;
    }

    pub fn update_envelope(&mut self) {
        let envelope_pace = self.data[NRX2 as usize] & NRX2_ENVELOPE_PACE_MASK;
        if envelope_pace != 0 {
            if self.envelope_timer > 0 {
                self.envelope_timer -= 1;
            }

            if self.envelope_timer == 0 {
                let is_upwards = self.data[NRX2 as usize].get_bit(nXR2_ENVELOPE_DIRECTION_BIT);
                self.envelope_timer = envelope_pace;
                if self.volume < 0xF && is_upwards {
                    self.volume += 1;
                } else if self.volume > 0 && !is_upwards {
                    self.volume -= 1;
                }
            }
        }
    }
}