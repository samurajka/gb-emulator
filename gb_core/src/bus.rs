use crate::cart::{Cart, ROM_START, ROM_END};
use crate::ppu::{Ppu, VRAM_START, VRAM_END, LCD_REG_START, LCD_REG_STOP, PpuUpdateResult};
use crate::utils::*;
use crate::io::{Button, IO, IO_END as IO_END, IO_START};

pub struct Bus {
    ram: [u8; 0x6000],
    rom: Cart,
    ppu: Ppu,
    io: IO,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            ram: [0; 0x6000],
            rom: Cart::new(),
            ppu: Ppu::new(),
            io: IO::new(),
        }
    }

    pub fn read_ram(&self, address: u16) -> u8 {
        match address {
            ROM_START..=ROM_END => {
                self.rom.read_cart(address)
            },
            VRAM_START..=VRAM_END => {
                self.ppu.read_vram(address)
            },
            IO_START..=IO_END => {
                self.io.read_u8(address)
            }
            LCD_REG_START..=LCD_REG_STOP => {
                self.ppu.read_lcd_reg(address)
            },
            _ => {
                let offset = address - VRAM_END - 1;
                self.ram[offset as usize]
            }
        }
    }

    pub fn write_ram(&mut self, address: u16, value: u8) {
        match address {
            ROM_START..=ROM_END => {
                self.rom.write_cart(address, value);
            },
            VRAM_START..=VRAM_END => {
                self.ppu.write_vram(address, value);
            },
            IO_START..=IO_END => {
                self.io.write_u8(address, value);
            }
            LCD_REG_START..=LCD_REG_STOP => {
                self.ppu.write_lcd_reg(address, value);
            },
            _ => {
                let offset = address - VRAM_END - 1;
                self.ram[offset as usize] = value;
            }
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom.load_cart(data);
    }

    pub fn update_ppu(&mut self, cycles: u8) -> PpuUpdateResult {
        return self.ppu.update(cycles)
    }

    pub fn render(&self) -> [u8; DISPLAY_BUFFER] {
        self.ppu.render()
    }

    pub fn press_button(&mut self, button: Button, pressed: bool) {
        self.io.set_button(button, pressed);
    }
}