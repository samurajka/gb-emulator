pub mod opcodes;

use crate::{ppu, utils::*};
use crate::bus::Bus;
use crate::ppu::modes::LcdResult;
use crate::io::Button;

const IF: u16 = 0xFF0F; // Interupt flag memory address
const IE: u16 = 0xFFFF; // Interupt enabled memory address

#[derive(Copy, Clone, PartialEq)]
pub enum Register {
    A,
    B,
    C,
    D,
    E,
    F,
    H,
    L,
    HL, // this is not a single register but we will use it in get_register() and set_register(), more info there
}

#[derive(Copy, Clone)]
pub enum RegisterPair {
    AF,
    BC,
    DE,
    HL,
    SP
}

pub enum Flag {
    Z,
    N,
    H,
    C,
}

#[derive(Copy, Clone)]
pub enum Interrupts {
    Vblank,
    Stat,
    Timer,
    Serial,
    Joypad,
}

impl Interrupts {
    pub fn get_vector(&self) -> u16 {
        match *self {
            Interrupts::Vblank => { 0x0040 },
            Interrupts::Stat => { 0x0048 },
            Interrupts::Timer => { 0x0050 },
            Interrupts::Serial => { 0x0058 },
            Interrupts::Joypad => { 0x0060 },
        }
    }
}

const INTERUPT_PRIORITIES: [Interrupts; 5] = [
    Interrupts::Vblank,
    Interrupts::Stat,
    Interrupts:: Timer,
    Interrupts::Serial,
    Interrupts::Joypad,
];

pub struct Cpu {
    pc: u16, // program counter
    sp: u16, // stack pointer
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: u8,
    h: u8,
    l: u8,
    interupts_enabled: bool,
    halted: bool,
    bus: Bus,
    last_read: Option<u16>,
    last_write: Option<u16>,
    dirty_battery: bool,
}

impl Cpu {
    pub fn new() -> Self {
        let mut cpu = Self {
            pc: 0x0100,
            sp: 0xFFFE,
            a: 0x01,
            b: 0x00,
            c: 0x13,
            d: 0x00,
            e: 0xD8,
            f: 0xB0,
            h: 0x01,
            l: 0x4D,
            interupts_enabled: false,
            halted: false,
            bus: Bus::new(),
            last_read: None,
            last_write: None,
            dirty_battery: false,
        };

        cpu.write_ram(0xFF10, 0x80);
        cpu.write_ram(0xFF11, 0xBF);
        cpu.write_ram(0xFF12, 0xF3);
        cpu.write_ram(0xFF14, 0xBF);
        cpu.write_ram(0xFF16, 0x3F);
        cpu.write_ram(0xFF19, 0xBF);
        cpu.write_ram(0xFF1A, 0x7F);
        cpu.write_ram(0xFF1B, 0xFF);
        cpu.write_ram(0xFF1C, 0x9F);
        cpu.write_ram(0xFF1E, 0xBF);
        cpu.write_ram(0xFF20, 0xFF);
        cpu.write_ram(0xFF23, 0xBF);
        cpu.write_ram(0xFF24, 0x77);
        cpu.write_ram(0xFF25, 0xF3);
        cpu.write_ram(0xFF26, 0xF1); // 0xF0 for Super GB
        cpu.write_ram(0xFF40, 0x91);
        cpu.write_ram(0xFF47, 0xFC);
        cpu.write_ram(0xFF48, 0xFF);
        cpu.write_ram(0xFF49, 0xFF);

        cpu
    }

    pub fn get_register(&self, r: Register) -> u8 {
        match r {
            Register::A => { self.a },
            Register::B => { self.b },
            Register::C => { self.c },
            Register::D => { self.d },
            Register::E => { self.e },
            Register::F => { self.f },
            Register::H => { self.h },
            Register::L => { self.l },
            Register::HL => {  // instead of getting the HL register we get the value in memory at address stored in HL
                let address = self.get_register_pair(RegisterPair::HL);
                self.read_ram(address)
            }
        }
    }

    pub fn set_register(&mut self, r: Register, value: u8) {
        match r {
            Register::A => { self.a = value },
            Register::B => { self.b = value },
            Register::C => { self.c = value },
            Register::D => { self.d = value },
            Register::E => { self.e = value },
            Register::F => { self.f = value & 0xF0},
            Register::H => { self.h = value },
            Register::L => { self.l = value },
            Register::HL => { // instead of setting the HL register we set the value in memory at address stored in HL
                let address = self.get_register_pair(RegisterPair::HL);
                self.write_ram(address, value)
            }
        }
    }

    pub fn get_register_pair(&self, rp: RegisterPair) -> u16 {
        match rp {
            RegisterPair::AF => { merge_bytes(self.a, self.f) },
            RegisterPair::BC => { merge_bytes(self.b, self.c) },
            RegisterPair::DE => { merge_bytes(self.d, self.e) },
            RegisterPair::HL => { merge_bytes(self.h, self.l) },
            RegisterPair::SP => { self.sp },
        }
    }

    pub fn set_register_pair(&mut self, rp: RegisterPair, value: u16) {
        let high = value.high_byte();
        let low = value.low_byte();

        match rp {
            RegisterPair::AF => {
                self.set_register(Register::A, high);
                self.set_register(Register::F, low);
            },
            RegisterPair::BC => {
                self.set_register(Register::B, high);
                self.set_register(Register::C, low);
            },
            RegisterPair::DE => {
                self.set_register(Register::D, high);
                self.set_register(Register::E, low);
            },
            RegisterPair::HL => {
                self.set_register(Register::H, high);
                self.set_register(Register::L, low);
            },
            RegisterPair::SP => { self.sp = value },
        }
    }

    pub fn get_pc(&self) -> u16 {
        self.pc
    }

    pub fn set_pc(&mut self, value: u16) {
        self.pc = value;
    }

    pub fn get_flag(&self, f: Flag) -> bool {
        match f {
            Flag::Z => { (self.f & 0b1000_0000) != 0 },
            Flag::N => { (self.f & 0b0100_0000) != 0 },
            Flag::H => { (self.f & 0b0010_0000) != 0 },
            Flag::C => { (self.f & 0b0001_0000) != 0 },
        }
    }

    pub fn set_flag(&mut self, f: Flag, value: bool) {
        if value {
            match f {
                Flag::Z => { self.f |= 0b1000_0000 },
                Flag::N => { self.f |= 0b0100_0000 },
                Flag::H => { self.f |= 0b0010_0000 },
                Flag::C => { self.f |= 0b0001_0000 },
            }
        } else {
            match f {
                Flag::Z => { self.f &= 0b0111_0000 },
                Flag::N => { self.f &= 0b1011_0000 },
                Flag::H => { self.f &= 0b1101_0000 },
                Flag::C => { self.f &= 0b1110_0000 },
            }
        }
    }

    pub fn set_interupt(&mut self, enable: bool) {
        self.interupts_enabled = enable;
    }

    pub fn set_halted(&mut self, halt: bool) {
        self.halted = halt;
    }

    pub fn fetch(&mut self) -> u8 {
        let value = self.read_ram(self.pc);
        self.pc += 1;
        value
    }

    pub fn fetch_u16(&mut self) -> u16 {
        let low = self.fetch();
        let high = self.fetch();
        let value = merge_bytes(high, low);
        value
    }

    pub fn read_ram(&self, address: u16) -> u8 {
        self.bus.read_ram(address)
    }

    pub fn write_ram(&mut self, address: u16, value: u8) {
        self.last_write = Some(address);
        self.dirty_battery |= self.bus.write_ram(address, value);
    }

    pub fn decrement_register_pair(&mut self, rp: RegisterPair) {
        let value = self.get_register_pair(rp);
        let decremented = value.wrapping_sub(1);
        self.set_register_pair(rp, decremented);
    }

    pub fn incremented_register_pair(&mut self, rp: RegisterPair) {
        let value = self.get_register_pair(rp);
        let incremented = value.wrapping_add(1);
        self.set_register_pair(rp, incremented);
    }

    pub fn decrement_register(&mut self, r: Register) {
        let value = self.get_register(r);
        let decremented = value.wrapping_sub(1);
        let set_h = check_h_borrow_u8(value, 1);

        self.set_register(r, decremented);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::Z, decremented == 0);
        self.set_flag(Flag::H, set_h);
    }

    pub fn increment_register(&mut self, r: Register) {
        let value = self.get_register(r);
        let incremented = value.wrapping_add(1);
        let set_h = check_h_carry_u8(value, 1);

        self.set_register(r, incremented);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::Z, incremented == 0);
        self.set_flag(Flag::H, set_h);
    }

    pub fn a_and_u8(&mut self, value: u8) {
        let mut a = self.get_register(Register::A);
        a &= value;

        self.set_register(Register::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, true);
        self.set_flag(Flag::C, false);
    }

    pub fn a_or_u8(&mut self, value: u8) {
        let mut a = self.get_register(Register::A);
        a |= value;

        self.set_register(Register::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, false);
    }

    pub fn a_xor_u8(&mut self, value: u8) {
        let mut a = self.get_register(Register::A);
        a ^= value;

        self.set_register(Register::A, a);
        self.set_flag(Flag::Z, a == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, false);
    }

    pub fn a_add_u8(&mut self, value: u8, adc: bool) {
        let mut carry = 0;
        if adc && self.get_flag(Flag::C) {
            carry = 1;
        }

        let a = self.get_register(Register::A);
        let result1 = a.overflowing_add(value);
        let h_check1 = check_h_carry_u8(a, value);
        let result2 = result1.0.overflowing_add(carry);
        let h_check2 = check_h_carry_u8(result1.0, carry);
        let set_h = h_check1 || h_check2;
        let set_c = result1.1 || result2.1;

        self.set_register(Register::A, result2.0);
        self.set_flag(Flag::Z, result2.0 == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, set_c);
    }

    pub fn a_sub_u8(&mut self, value: u8, sbc: bool) {
        let mut carry = 0;
        if sbc && self.get_flag(Flag::C) {
            carry = 1;
        }

        let a = self.get_register(Register::A);
        let result1 = a.overflowing_sub(value);
        let h_check1 = check_h_borrow_u8(a, value);
        let result2 = result1.0.overflowing_sub(carry);
        let h_check2 = check_h_borrow_u8(result1.0, carry);
        let set_h = h_check1 || h_check2;

        self.set_register(Register::A, result2.0);
        self.set_flag(Flag::Z, result2.0 == 0);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, result1.1 || result2.1);
    }

    pub fn a_cp_u8(&mut self, value: u8) {
        let a = self.get_register(Register::A);
        let set_h = check_h_borrow_u8(a, value);

        self.set_flag(Flag::Z, a == value);
        self.set_flag(Flag::N, true);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, a < value);
    }

    pub fn r16_add_r16(&mut self, destination: RegisterPair, source: RegisterPair) {
        let dst_value = self.get_register_pair(destination);
        let src_value = self.get_register_pair(source);
        let result = dst_value.overflowing_add(src_value);
        let set_h = check_h_carry_u16(dst_value, src_value);

        self.set_register_pair(destination, result.0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, set_h);
        self.set_flag(Flag::C, result.1);
    }

    pub fn pop(&mut self) -> u16 {
        assert_ne!(self.sp, 0xFFFE, "Trying to pop empty stack");
        let low = self.read_ram(self.sp);
        let high = self.read_ram(self.sp + 1);
        let value = merge_bytes(high, low);
        self.sp += 2;
        return value;
    }

    pub fn push(&mut self, value: u16) {
        self.sp -= 2;
        self.write_ram(self.sp, value.low_byte());
        self.write_ram(self.sp + 1, value.high_byte());
    }

    pub fn bit_rotate_left(&mut self, register: Register, carry: bool) {
        let value = self.get_register(register);
        let msb = value.get_bit(7);
        let mut new = value.rotate_left(1);
        if carry {
            new.set_bit(0, self.get_flag(Flag::C));
        }
        self.set_register(register, new);
        self.set_flag(Flag::Z, new == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, msb);
    }

    pub fn bit_rotate_right(&mut self, register: Register, carry: bool) {
        let value = self.get_register(register);
        let lsb = value.get_bit(0);
        let mut new = value.rotate_right(1);
        if carry {
            new.set_bit(7, self.get_flag(Flag::C));
        }
        self.set_register(register, new);
        self.set_flag(Flag::Z, new == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, lsb);
    }

    pub fn bit_shift_left(&mut self, register: Register) {
        let value = self.get_register(register);
        let msb = value.get_bit(7);
        let result = value.wrapping_shl(1);

        self.set_register(register, result);
        self.set_flag(Flag::Z, result == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, msb);
    }

    pub fn bit_shift_right(&mut self, register: Register, arithmetic: bool) {
        let value = self.get_register(register);
        let lsb = value.get_bit(0);
        let msb = value.get_bit(7);
        let mut result = value.wrapping_shr(1);
        if arithmetic { result.set_bit(7, msb); }

        self.set_register(register, result);
        self.set_flag(Flag::Z, result == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, lsb);
    }

    pub fn swap_bits(&mut self, register: Register) {
        let value = self.get_register(register);
        let low = value & 0xF;
        let high = (value & 0xF0) >> 4;
        let result = (low << 4) | high;

        self.set_register(register, result);
        self.set_flag(Flag::Z, result == 0);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, false);
        self.set_flag(Flag::C, false);
    }

    pub fn test_bit(&mut self, register: Register, bit: u8) {
        let byte = self.get_register(register);
        let value = byte.get_bit(bit);

        self.set_flag(Flag::Z, !value);
        self.set_flag(Flag::N, false);
        self.set_flag(Flag::H, true);
    }

    pub fn write_bit(&mut self, register: Register, bit: u8, set: bool) {
        let mut byte = self.get_register(register);
        byte.set_bit(bit, set);
        self.set_register(register, byte);
    }

    pub fn tick(&mut self) -> bool {
        self.last_read = None;
        self.last_write = None;
        let mut draw_time = false;
        let cycles = if self.halted { 1 } else { opcodes::execute(self) };
        let ppu_result = self.bus.update_ppu(cycles);
        if ppu_result.interupt {
            self.enable_interupt_type(Interrupts::Stat, true);
        }
        
        match ppu_result.lcd_result {
            LcdResult::RenderFrame => {
                self.bus.render_scanline();
                self.enable_interupt_type(Interrupts::Vblank, true);
                draw_time = true;
            },
            LcdResult::RenderLine => {
                self.bus.render_scanline();
            }
            _ => {},
        }

        self.bus.update_apu(cycles);
        
        let timer_interupt = self.bus.update_timer(cycles);
        if timer_interupt {
            self.enable_interupt_type(Interrupts::Timer, true);
        }

        if let Some(interupt) = self.check_for_interupts() {
            self.trigger_interupt(interupt);
        }

        draw_time
    }

    pub fn render(&self) -> [u8; DISPLAY_BUFFER] {
        self.bus.render()
    }

    pub fn load_rom(&mut self, rom: &[u8]) {
        self.bus.load_rom(rom);
    }

    fn check_for_interupts(&mut self) -> Option<Interrupts> {
        if !self.interupts_enabled && !self.halted {
            return None;
        }

        let if_value = self.read_ram(IF);
        let ie_value = self.read_ram(IE);
        let interupt_flags = if_value & ie_value;
        for (i, interupt) in INTERUPT_PRIORITIES.iter().enumerate() {
            if interupt_flags.get_bit(i as u8) {
                return Some(*interupt);
            }
        }
        None
    }

    fn enable_interupt_type(&mut self, interupt: Interrupts, enable: bool) {
        let mut if_value = self.read_ram(IF);
        match interupt {
            Interrupts::Vblank => { if_value.set_bit(0, enable) },
            Interrupts::Stat => { if_value.set_bit(1, enable) },
            Interrupts::Timer => { if_value.set_bit(2, enable) },
            Interrupts::Serial => { if_value.set_bit(3, enable) },
            Interrupts::Joypad => { if_value.set_bit(4, enable) },
        }
        self.write_ram(IF, if_value);
    }

    fn trigger_interupt(&mut self, interupt: Interrupts) {
        self.halted = false;

        if self.interupts_enabled {
            self.interupts_enabled = false;

            let vector = interupt.get_vector();
            self.push(self.pc);
            self.set_pc(vector);

            self.enable_interupt_type(interupt, false);
        }
    }

    pub fn press_button(&mut self, button: Button, pressed: bool) {
        self.bus.press_button(button, pressed);
        self.enable_interupt_type(Interrupts::Joypad, true);
    }

    pub fn get_title(&self) -> &str {
        self.bus.get_title()
    }

    pub fn clean_battery(&mut self) {
        self.dirty_battery = false;
    }

    pub fn is_battery_dirty(&self) -> bool {
        self.dirty_battery
    }

    pub fn get_battery_data(&self) -> &[u8] {
        self.bus.get_battery_data()
    }

    pub fn set_battery_data(&mut self, data: &[u8]) {
        self.bus.set_battery_data(data);
    }

    pub fn has_battery(&self) -> bool {
        self.bus.has_battery()
    }
}