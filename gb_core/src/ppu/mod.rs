mod tile;
pub mod modes;

use std::mem::offset_of;
use modes::{Lcd, LcdMode, LcdResult};

use tile::Tile;

pub const VRAM_START: u16 = 0x8000;
pub const VRAM_END: u16 = 0x9FFF;

const TILE_SET_START: u16 = 0x8000;
const TILE_SET_END: u16 = 0x97FF;
const TILE_MAP_START: u16 = 0x9800;
const TILE_MAP_END: u16 = 0x9FFF;

const BYTES_PER_TILE: u16 = 16;
const NUM_TILES: usize = 384;
const TILE_MAP_SIZE: usize = (TILE_MAP_END - TILE_MAP_START + 1) as usize;

pub struct Ppu {
    tiles: [Tile; NUM_TILES],
    maps: [u8; TILE_MAP_SIZE],
    lcd: Lcd,
}

pub struct PpuUpdateResult {
    pub lcd_result: LcdResult,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            tiles: [Tile::new(); NUM_TILES],
            maps: [0; TILE_MAP_SIZE],
            lcd: Lcd::new(),
        }
    }

    pub fn read_vram(&self, address: u16) -> u8 {
        match address {
            TILE_SET_START..=TILE_SET_END => {
                let relative_address = address - TILE_SET_START;
                let tile_index = relative_address / BYTES_PER_TILE;
                let offset = relative_address % BYTES_PER_TILE;
                self.tiles[tile_index as usize].read_u8(offset)
            },
            TILE_MAP_START..=TILE_MAP_END => {
                let relative_address = address - TILE_MAP_START;
                self.maps[relative_address as usize]
            },
            _ => { unreachable!() }
        }
    }

    pub fn write_vram(&mut self, address: u16, value: u8) {
        match address {
            TILE_SET_START..=TILE_SET_END => {
                let relative_address= address - TILE_SET_START;
                let tile_index = relative_address / BYTES_PER_TILE;
                let offset = relative_address % BYTES_PER_TILE;
                self.tiles[tile_index as usize].write_u8(offset, value);
            },
            TILE_MAP_START..=TILE_MAP_END => {
                let relative_address = address - TILE_MAP_START;
                self.maps[relative_address as usize] = value;
            },
            _ => { unreachable!() }
        }
    }

    pub fn update(&mut self, cycles: u8) -> PpuUpdateResult {
        let lcd_result = self.lcd.step(cycles);
        PpuUpdateResult { lcd_result }
    }
}