use crate::cart::{Cart, EXTERNAL_RAM_END, EXTERNAL_RAM_START, ROM_END, ROM_START};
use crate::ppu::{Ppu, VRAM_START, VRAM_END, LCD_REG_START, LCD_REG_STOP, PpuUpdateResult, OAM_START, OAM_END};
use crate::utils::*;
use crate::io::{Button, IO, IO_END as IO_END, IO_START};
use crate::wram::{ECHO_END, WRAM, WRAM_END, WRAM_START};
use crate::apu::{Apu, ARAM_START, ARAM_END};

const OAM_DMA: u16 = 0xFF46;

const HRAM_START: u16   = 0xFF80;
const HRAM_END: u16     = 0xFFFF;
const HRAM_SIZE: usize  = (HRAM_END - HRAM_START + 1) as usize;

pub struct Bus {
    //ram: [u8; 0x6000],
    rom: Cart,
    ppu: Ppu,
    apu: Apu,
    io: IO,
    wram: WRAM,
    hram: [u8; HRAM_SIZE],
}

impl Bus {
    pub fn new() -> Self {
        Self {
            //ram: [0; 0x6000],
            rom: Cart::new(),
            ppu: Ppu::new(),
            io: IO::new(),
            wram: WRAM::new(),
            hram: [0; HRAM_SIZE],
            apu: Apu::new()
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
            EXTERNAL_RAM_START..=EXTERNAL_RAM_END => {
                self.rom.read_ram(address)
            },
            WRAM_START..=ECHO_END => {
                self.wram.read_u8(address)
            },
            OAM_START..=OAM_END => {
                self.ppu.read_oam(address)
            },
            IO_START..=IO_END => {
                self.io.read_u8(address)
            },
            ARAM_START..=ARAM_END => {
                self.apu.read_u8(address)
            }
            LCD_REG_START..=LCD_REG_STOP => {
                self.ppu.read_lcd_reg(address)
            },
            HRAM_START..=HRAM_END => {
                let relative_address = address - HRAM_START;
                self.hram[relative_address as usize]
            },
            _ => {
                //let offset = address - VRAM_END - 1;
                //self.ram[offset as usize]
                0
            }
        }
    }

    pub fn write_ram(&mut self, address: u16, value: u8) -> bool {
        let mut battery_write = false;
        match address {
            ROM_START..=ROM_END => {
                self.rom.write_cart(address, value);
            },
            VRAM_START..=VRAM_END => {
                self.ppu.write_vram(address, value);
            },
            EXTERNAL_RAM_START..=EXTERNAL_RAM_END => {
                self.rom.write_ram(address, value);
                battery_write = true;
            },
            WRAM_START..=ECHO_END => {
                self.wram.write_u8(address, value);
            },
            OAM_START..=OAM_END => {
                self.ppu.write_oam(address, value);
            },
            IO_START..=IO_END => {
                self.io.write_u8(address, value);
            },
            ARAM_START..=ARAM_END => {
                self.apu.write_u8(address, value);
            }
            LCD_REG_START..=LCD_REG_STOP => {
                if address == OAM_DMA {
                    self.dma_transfer(value);
                }
                self.ppu.write_lcd_reg(address, value);
            },
            HRAM_START..=HRAM_END => {
                let relative_address = address - HRAM_START;
                self.hram[relative_address as usize] = value;
            },
            _ => {
                //let offset = address - VRAM_END - 1;
                //self.ram[offset as usize] = value;
                {}
            }
        }
        battery_write
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom.load_cart(data);
    }

    pub fn update_ppu(&mut self, cycles: u8) -> PpuUpdateResult {
        return self.ppu.update(cycles)
    }

    pub fn update_apu(&mut self, cycles: u8) {
        self.apu.update(cycles);
    }

    pub fn render(&self) -> [u8; DISPLAY_BUFFER] {
        self.ppu.render()
    }

    pub fn render_scanline(&mut self) {
        self.ppu.render_scanline();
    }

    pub fn press_button(&mut self, button: Button, pressed: bool) {
        self.io.set_button(button, pressed);
    }

    fn dma_transfer(&mut self, value: u8) {
        let source = (value as u16) << 8;
        for i in 0..0xA0 {
            let value = self.read_ram(source + i);
            self.write_ram(OAM_START + i, value);
        }
    }

    pub fn update_timer(&mut self, m_cycles: u8) -> bool {
        self.io.update_timer(m_cycles)
    }

    pub fn get_title(&self) -> &str {
        self.rom.get_title()
    }

    pub fn get_battery_data(&self) -> &[u8] {
        self.rom.get_battery_data()
    }

    pub fn has_battery(&self) -> bool {
        self.rom.has_battery()
    }

    pub fn set_battery_data(&mut self, data: &[u8]) {
        self.rom.set_battery_data(data);
    }
}