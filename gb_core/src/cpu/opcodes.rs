use std::sync::WaitTimeoutResult;

use crate::cpu::RegisterPair::BC;
use crate::cpu::*;
use crate::utils::*;

const OPCODES: [fn(&mut Cpu) -> u8; 256] = [
//   00       01      02      03       04       05       06       07       08      09      0A      0B         0C       0D       0E      0F
    nop_00,  ld_01,  ld_02,  inc_03,  inc_04,  dec_05,  ld_06,   rlca_07, ld_08,  add_09, ld_0a,  dec_0b,    inc_0c,  dec_0d,  ld_0e,  rrca_0f, // 00
    stop_10, ld_11,  ld_12,  inc_13,  inc_14,  dec_15,  ld_16,   rla_17,  jr_18,  add_19, ld_1a,  dec_1b,    inc_1c,  dec_1d,  ld_1e,  rra_1f, // 10
    jr_20,   ld_21,  ld_22,  inc_23,  inc_24,  dec_25,  ld_26,   daa_27,  jr_28,  add_29, ld_2a,  dec_2b,    inc_2c,  dec_2d,  ld_2e,  todo, // 20
    jr_30,   ld_31,  ld_32,  inc_33,  inc_34,  dec_35,  ld_36,   scf_37,  jr_38,  add_39, ld_3a,  dec_3b,    inc_3c,  dec_3d,  ld_3e,  ccf_3f, // 30
    ld_40,   ld_41,  ld_42,  ld_43,   ld_44,   ld_45,   ld_46,   ld_47,   ld_48,  ld_49,  ld_4a,  ld_4b,     ld_4c,   ld_4d,   ld_4e,  ld_4f, // 40
    ld_50,   ld_51,  ld_52,  ld_53,   ld_54,   ld_55,   ld_56,   ld_57,   ld_58,  ld_59,  ld_5a,  ld_5b,     ld_5c,   ld_5d,   ld_5e,  ld_5f, // 50
    ld_60,   ld_61,  ld_62,  ld_63,   ld_64,   ld_65,   ld_66,   ld_67,   ld_68,  ld_69,  ld_6a,  ld_6b,     ld_6c,   ld_6d,   ld_6e,  ld_6f, // 60
    ld_70,   ld_71,  ld_72,  ld_73,   ld_74,   ld_75,   halt_76, ld_77,   ld_78,  ld_79,  ld_7a,  ld_7b,     ld_7c,   ld_7d,   ld_7e,  ld_7f, // 70
    add_80,  add_81, add_82, add_83,  add_84,  add_85,  add_86,  add_87,  adc_88, adc_89, adc_8a, adc_8b,    adc_8c,  adc_8d,  adc_8e, adc_8f, // 80
    sub_90,  sub_91, sub_92, sub_93,  sub_94,  sub_95,  sub_96,  sub_97,  sbc_98, sbc_99, sbc_9a, sbc_9b,    sbc_9c,  sbc_9d,  sbc_9e, sbc_9f, // 90
    and_a0,  and_a1, and_a2, and_a3,  and_a4,  and_a5,  and_a6,  and_a7,  xor_a8, xor_a9, xor_aa, xor_ab,    xor_ac,  xor_ad,  xor_ae, xor_af, // A0
    or_b0,   or_b1,  or_b2,  or_b3,   or_b4,   or_b5,   or_b6,   or_b7,   cp_b8,  cp_b9,  cp_ba,  cp_bb,     cp_bc,   cp_bd,   cp_be,  cp_bf, // B0
    ret_c0,  pop_c1, jp_c2,  jp_c3,   call_c4, push_c5, add_c6,  rst_c7,  ret_c8, ret_c9, jp_ca,  prefix_cb, call_cc, call_cd, adc_ce, rst_cf, // C0
    ret_d0,  pop_d1, jp_d2,  invalid, call_d4, push_d5, sub_d6,  rst_d7,  ret_d8, todo,   jp_da,  invalid,   call_dc, invalid, sbc_de, rst_df, // D0
    ld_e0,   pop_e1, ld_e2,  invalid, invalid, push_e5, and_e6,  rst_e7,  add_e8, jp_e9,  ld_ea,  invalid,   invalid, invalid, xor_ee, rst_ef, // E0
    ld_f0,   pop_f1, ld_f2,  di_f3,   invalid, push_f5, or_f6,   rst_f7,  ld_f8,  ld_f9,  ld_fa,  ei_fb,     invalid, invalid, cp_fe,  rst_ff, // F0
];

fn todo(cpu: &mut Cpu) -> u8 {
    todo!();
}

pub fn execute(cpu: &mut Cpu) -> u8 {
    let op_index = cpu.fetch();
    OPCODES[op_index as usize](cpu)
}

// Special instruction, separated from the rest
// PREFIX CB
fn prefix_cb(cpu: &mut Cpu) -> u8 {
    let cb_index = cpu.fetch();
    execute_cb(cpu, cb_index)
}

fn get_cb_register(op: u8) -> Register {
    match op & 0b111 {
        0 => { Register::B },
        1 => { Register::C },
        2 => { Register::D },
        3 => { Register::E },
        4 => { Register::H },
        5 => { Register::L },
        6 => { Register::HL },
        7 => { Register::A },
        _ => unreachable!()
    }
}

fn execute_cb(cpu: &mut Cpu, op: u8) -> u8 {
    let cb_register = get_cb_register(op);
    let mut result = if cb_register == Register::HL { 4 } else { 2 };
    match op {
        0x00..=0x07 => { cpu.bit_rotate_left(cb_register, false); },
        0x08..=0x0F => { cpu.bit_rotate_right(cb_register, false); },
        0x10..=0x17 => { cpu.bit_rotate_left(cb_register, true); },
        0x18..=0x1F => { cpu.bit_rotate_right(cb_register, true); },
        0x20..=0x27 => { cpu.bit_shift_left(cb_register); },
        0x28..=0x2F => { cpu.bit_shift_right(cb_register, true); },
        0x30..=0x37 => { cpu.swap_bits(cb_register); },
        0x38..=0x3F => { cpu.bit_shift_right(cb_register, false); },
        0x40..=0x7F => { 
            let bit = (op & 0b111000) >> 3;
            cpu.test_bit(cb_register, bit);
            if cb_register == Register::HL { result = 3; }
         },
        0x80..=0xBF => { 
            let bit = (op & 0b111000) >> 3;
            cpu.write_bit(cb_register, bit, false);
         },
        0xC0..=0xFF => { 
            let bit = (op & 0b111000) >> 3;
            cpu.write_bit(cb_register, bit, true);
         },
    }
    result
}

fn invalid(_cpu: &mut Cpu) -> u8 {
    panic!("Invalid instruction code");
}

// NOP  an instruction that does nothing
fn nop_00(_cpu: &mut Cpu) -> u8 {
    1
}

// LD BC, u16
fn ld_01(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch_u16();
    cpu.set_register_pair(RegisterPair::BC, value);
    3
}

// LD (BC), A
fn ld_02(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    let address = cpu.get_register_pair(RegisterPair::BC);
    cpu.write_ram(address, value);
    2
}

// INC BC
fn inc_03(cpu: &mut Cpu) -> u8 {
    cpu.incremented_register_pair(RegisterPair::BC);
    2
}

// INC B
fn inc_04(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::B);
    1
}

// DEC B
fn dec_05(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::B);
    1
}

// LD B, u8
fn ld_06(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::B, value);
    2
}

// RLCA
fn rlca_07(cpu: &mut Cpu) -> u8 {
    cpu.bit_rotate_left(Register::A, false);
    cpu.set_flag(Flag::Z, false);
    1
}

// LD (u16), SP
fn ld_08(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    let value = cpu.get_register_pair(RegisterPair::SP);
    cpu.write_ram(address, value.low_byte());
    cpu.write_ram(address + 1, value.high_byte());
    5
}

// ADD HL, BC
fn add_09(cpu: &mut Cpu) -> u8 {
    cpu.r16_add_r16(RegisterPair::HL, RegisterPair::BC);
    2
}

// LD A, (BC)
fn ld_0a(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::BC);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    2
}

// DEC BC
fn dec_0b(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register_pair(RegisterPair::BC);
    2
}

// INC C
fn inc_0c(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::C);
    1
}

// DEC C
fn dec_0d(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::C);
    1
}

// LD C, u8
fn ld_0e(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::C, value);
    2
}

// RRCA
fn rrca_0f(cpu: &mut Cpu) -> u8 {
    cpu.bit_rotate_right(Register::A, false);
    cpu.set_flag(Flag::Z, false);
    1
}

// STOP
fn stop_10(cpu: &mut Cpu) -> u8 {
    1
}

// LD DE, u16
fn ld_11(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch_u16();
    cpu.set_register_pair(RegisterPair::DE, value);
    3
}

// LD (DE), A
fn ld_12(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::DE);
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    2
}

// INC DE
fn inc_13(cpu: &mut Cpu) -> u8 {
    cpu.incremented_register_pair(RegisterPair::DE);
    2
}

// INC D
fn inc_14(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::D);
    1
}

// DEC D
fn dec_15(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::D);
    1
}

// LD D, u8
fn ld_16(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::D, value);
    2
}

// RLA
fn rla_17(cpu: &mut Cpu) -> u8 {
    cpu.bit_rotate_left(Register::A, true);
    cpu.set_flag(Flag::Z, false);
    1
}

// JR i8
fn jr_18(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as u16;
    let mut pc = cpu.get_pc();
    pc = pc.wrapping_add(offset);
    cpu.set_pc(pc);
    3
}

// LD HL, DE
fn add_19(cpu: &mut Cpu) -> u8 {
    cpu.r16_add_r16(RegisterPair::HL, RegisterPair::DE);
    2
}

// LD A, (DE)
fn ld_1a(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::DE);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    2
}

// DEC DE
fn dec_1b(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register_pair(RegisterPair::DE);
    2
}

// INC E
fn inc_1c(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::E);
    1
}

// DEC E
fn dec_1d(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::E);
    1
}

// LD E, u8
fn ld_1e(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::E, value);
    2
}

// RRA
fn rra_1f(cpu: &mut Cpu) -> u8 {
    cpu.bit_rotate_right(Register::A, true);
    cpu.set_flag(Flag::Z, false);
    1
}

// JR NZ, i8
fn jr_20(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as u16;
    let mut pc = cpu.get_pc();
    pc = pc.wrapping_add(offset);
    if !cpu.get_flag(Flag::Z) {
        cpu.set_pc(pc);
        3
    } else {
        2
    }
}

// LD HL, u16
fn ld_21(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch_u16();
    cpu.set_register_pair(RegisterPair::HL, value);
    3
}

// LD (HL+), A
fn ld_22(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    cpu.set_register_pair(RegisterPair::HL, address.wrapping_add(1));
    2
}

// INC HL
fn inc_23(cpu: &mut Cpu) -> u8 {
    cpu.incremented_register_pair(RegisterPair::HL);
    2
}

// INC H
fn inc_24(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::H);
    1
}

// DEC H
fn dec_25(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::H);
    1
}

// LD H, u8
fn ld_26(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::H, value);
    2
}

// DAA
fn daa_27(cpu: &mut Cpu) -> u8 {
    let mut a cpu.get_register(Register::A) as i32;

    if cpu.get_flag(Flag::N) {
        if cpu.get_flag(Flag::H) {
            a = (a - 6) & 0xFF;
        }
        if cpu.get_flag(Flag::C) {
            a -= 0x60;
        }
    } else {
        if cpu.get_flag(Flag::H) || (a & 0x0F) > 0x09 {
            a += 0x06;
        }
        if cpu.get_flag(Flag::C) || a > 0x9F {
            a += 0x60;
        }
    }

    if (a & 0x100) == 0x100 {
        cpu.set_flag(Flag::C, true);
    }
    a &= 0xFF;
    cpu.set_register(Register::A, a as u8);
    cpu.set_flag(Flag::Z, a == 0);
    cpu.set_flag(Flag::H, false);

    1
}

// JR Z, i8
fn jr_28(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as u16;
    let mut pc = cpu.get_pc();
    pc = pc.wrapping_add(offset);
    if cpu.get_flag(Flag::Z) {
        cpu.set_pc(pc);
        3
    } else {
        2
    }
}

// ADD HL, HL
fn add_29(cpu: &mut Cpu) -> u8 {
    cpu.r16_add_r16(RegisterPair::HL, RegisterPair::HL);
    2
}

// LD A, (HL+)
fn ld_2a(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    cpu.set_register_pair(RegisterPair::HL, address.wrapping_add(1));
    2
}

// DEC HL
fn dec_2b(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register_pair(RegisterPair::HL);
    2
}

// INC L
fn inc_2c(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::L);
    1
}

// DEC L
fn dec_2d(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::L);
    1
}

// LD L, u8
fn ld_2e(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::L, value);
    2
}

// CPL
fn cpl_2f(cpu: &mut Cpu) -> u8 {
    let a = cpu.get_register(Register::A);
    cpu.set_register(Register::A, !a);
    cpu.set_flag(Flag::N, true);
    cpu.set_flag(Flag::H, true);
    1
}

// JR NC, i8
fn jr_30(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as u16;
    let mut pc = cpu.get_pc();
    pc = pc.wrapping_add(offset);
    if !cpu.get_flag(Flag::C) {
        cpu.set_pc(pc);
        3
    } else {
        2
    }
}

// LD SP, u16
fn ld_31(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch_u16();
    cpu.set_register_pair(RegisterPair::SP, value);
    3
}

// LD (HL-), A
fn ld_32(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    cpu.set_register_pair(RegisterPair::HL, address.wrapping_sub(1));
    2
}

// INC SP
fn inc_33(cpu: &mut Cpu) -> u8 {
    cpu.incremented_register_pair(RegisterPair::SP);
    2
}

// INC (HL)
fn inc_34(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::HL);
    3
}

// DEC (HL)
fn dec_35(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::HL);
    3
}

// LD (HL), u8
fn ld_36(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    let address = cpu.get_register_pair(RegisterPair::HL);
    cpu.write_ram(address, value);
    3
}

// SCF
fn scf_37(cpu: &mut Cpu) -> u8 {
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::H, false);
    cpu.set_flag(Flag::C, true);
    1
}

// JR C, i8
fn jr_38(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as u16;
    let mut pc = cpu.get_pc();
    pc = pc.wrapping_add(offset);
    if cpu.get_flag(Flag::C) {
        cpu.set_pc(pc);
        3
    } else {
        2
    }
}

// ADD HL, SP
fn add_39(cpu: &mut Cpu) -> u8 {
    cpu.r16_add_r16(RegisterPair::HL, RegisterPair::SP);
    2
}

// LD A, (HL-)
fn ld_3a(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    cpu.set_register_pair(RegisterPair::HL, address.wrapping_add(1));
    2
}

// DEC SP
fn dec_3b(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register_pair(RegisterPair::SP);
    2
}

// INC A
fn inc_3c(cpu: &mut Cpu) -> u8 {
    cpu.increment_register(Register::A);
    1
}

// DEC A
fn dec_3d(cpu: &mut Cpu) -> u8 {
    cpu.decrement_register(Register::A);
    1
}

// LD A, u8
fn ld_3e(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.set_register(Register::A, value);
    2
}

// CCF
fn ccf_3f(cpu: &mut Cpu) -> u8 {
    let c = cpu.get_flag(Flag::C);
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::H, false);
    cpu.set_flag(Flag::C, !c);
    1
}

// LD B, B  copy to itself, this instruction does nothing
fn ld_40(_cpu: &mut Cpu) -> u8 {
    1
}

// LD B, C
fn ld_41(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::B, value);
    1
}

// LD B, D
fn ld_42(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::B, value);
    1
}

// LD B, E
fn ld_43(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::B, value);
    1
}

// LD B, H
fn ld_44(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::B, value);
    1
}

// LD B, L
fn ld_45(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::B, value);
    1
}

// LD B, (HL)
fn ld_46(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::B, value);
    2
}

// LD B, A
fn ld_47(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::B, value);
    1
}

// LD C, B
fn ld_48(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::C, value);
    1
}

// LD C, C
fn ld_49(_cpu: &mut Cpu) -> u8 {
    1
}

// LD C, D
fn ld_4a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::C, value);
    1
}

// LD C, E
fn ld_4b(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::C, value);
    1
}

// LD C, H
fn ld_4c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::C, value);
    1
}

// LD C, L
fn ld_4d(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::C, value);
    1
}

// LD C, (HL)
fn ld_4e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::C, value);
    2
}

// LD C, A
fn ld_4f(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::C, value);
    1
}

// LD D, B
fn ld_50(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::D, value);
    1
}

// LD D, C
fn ld_51(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::D, value);
    1
}

// LD D, D
fn ld_52(_cpu: &mut Cpu) -> u8 {
    1
}

// LD D, E
fn ld_53(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::D, value);
    1
}

// LD D, H
fn ld_54(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::D, value);
    1
}

// LD D, L
fn ld_55(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::D, value);
    1
}

// LD D, (HL)
fn ld_56(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::D, value);
    2
}

// LD D, A
fn ld_57(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::D, value);
    1
}

// LD E, B
fn ld_58(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::E, value);
    1
}

// LD E, C
fn ld_59(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::E, value);
    1
}

// LD E, D
fn ld_5a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::E, value);
    1
}

// LD E, E
fn ld_5b(_cpu: &mut Cpu) -> u8 {
    1
}

// LD E, H
fn ld_5c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::E, value);
    1
}

// LD E, L
fn ld_5d(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::E, value);
    1
}

// LD E, (HL)
fn ld_5e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::E, value);
    2
}

// LD E, A
fn ld_5f(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::E, value);
    1
}

// LD H, B
fn ld_60(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::H, value);
    1
}

// LD H, C
fn ld_61(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::H, value);
    1
}

// LD H, D
fn ld_62(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::H, value);
    1
}

// LD H, E
fn ld_63(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::H, value);
    1
}

// LD H, H
fn ld_64(_cpu: &mut Cpu) -> u8 {
    1
}

// LD H, L
fn ld_65(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::H, value);
    1
}

// LD H, (HL)
fn ld_66(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::H, value);
    2
}

// LD H, A
fn ld_67(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::H, value);
    1
}

// LD L, B
fn ld_68(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::L, value);
    1
}

// LD L, C
fn ld_69(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::L, value);
    1
}

// LD L, D
fn ld_6a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::L, value);
    1
}

// LD L, E
fn ld_6b(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::L, value);
    1
}

// LD L, H
fn ld_6c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::L, value);
    1
}

// LD L, L
fn ld_6d(_cpu: &mut Cpu) -> u8 {
    1
}

// LD L, (HL)
fn ld_6e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::L, value);
    2
}

// LD L, A
fn ld_6f(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.set_register(Register::L, value);
    1
}

// LD (HL), B
fn ld_70(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::B);
    cpu.write_ram(address, value);
    2
}

// LD (HL), C
fn ld_71(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::C);
    cpu.write_ram(address, value);
    2
}

// LD (HL), D
fn ld_72(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::D);
    cpu.write_ram(address, value);
    2
}

// LD (HL), E
fn ld_73(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::E);
    cpu.write_ram(address, value);
    2
}

// LD (HL), H
fn ld_74(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::H);
    cpu.write_ram(address, value);
    2
}

// LD (HL), L
fn ld_75(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::L);
    cpu.write_ram(address, value);
    2
}

// HALT
fn halt_76(cpu: &mut Cpu) -> u8 {
    cpu.set_halted(true);
    1
}

// LD (HL), A
fn ld_77(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    2
}

// LD A, B
fn ld_78(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.set_register(Register::A, value);
    1
}

// LD A, C
fn ld_79(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.set_register(Register::A, value);
    1
}

// LD A, D
fn ld_7a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.set_register(Register::A, value);
    1
}

// LD A, E
fn ld_7b(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.set_register(Register::A, value);
    1
}

// LD A, H
fn ld_7c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.set_register(Register::A, value);
    1
}

// LD A, L
fn ld_7d(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.set_register(Register::A, value);
    1
}

// LD A, (HL)
fn ld_7e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    2
}

// LD A, A
fn ld_7f(_cpu: &mut Cpu) -> u8 {
    1
}

// ADD A, B
fn add_80(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, C
fn add_81(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, D
fn add_82(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, E
fn add_83(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, H
fn add_84(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, L 
fn add_85(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_add_u8(value, false);
    1
}

// ADD A, (HL)
fn add_86(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_add_u8(value, false);
    2
}

// ADD A, A
fn add_87(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_add_u8(value, false);
    1
}

// ADC A, B
fn adc_88(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, C
fn adc_89(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, D
fn adc_8a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, E
fn adc_8b(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, H
fn adc_8c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, L
fn adc_8d(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_add_u8(value, true);
    1
}

// ADC A, (HL)
fn adc_8e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_add_u8(value, true);
    2
}

// ADC A, A
fn adc_8f(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_add_u8(value, true);
    1
}

// SUB A, B
fn sub_90(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, C
fn sub_91(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, D
fn sub_92(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, E
fn sub_93(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, H
fn sub_94(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, L
fn sub_95(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_sub_u8(value, false);
    1
}

// SUB A, (HL)
fn sub_96(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_sub_u8(value, false);
    2
}

// SUB A, A
fn sub_97(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_sub_u8(value, false);
    1
}

// SBC A, B
fn sbc_98(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_sub_u8(value, true);
    1
}

// SBC A, C
fn sbc_99(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_sub_u8(value, true);
    1
}

// SBC A, D
fn sbc_9a(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_sub_u8(value, true);
    1
}

// SBC A, E
fn sbc_9b(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_sub_u8(value, true);
    1
}

// SBC A, H
fn sbc_9c(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_sub_u8(value, true);
    1
}

// SBC A, L
fn sbc_9d(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_sub_u8(value,true);
    1
}

// SBC A, (HL)
fn sbc_9e(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_sub_u8(value, true);
    2
}

// SBC A, A
fn sbc_9f(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_sub_u8(value, true);
    1
}

// AND A, B
fn and_a0(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_and_u8(value);
    1
}

// AND A, C
fn and_a1(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_and_u8(value);
    1
}

// AND A, D
fn and_a2(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_and_u8(value);
    1
}

// AND A, E
fn and_a3(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_and_u8(value);
    1
}

// AND A, H
fn and_a4(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_and_u8(value);
    1
}

// AND A, L
fn and_a5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_and_u8(value);
    1
}

// AND A, (HL)
fn and_a6(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_and_u8(value);
    2
}

// AND A, A
fn and_a7(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_and_u8(value);
    1
}

// XOR A, B
fn xor_a8(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_xor_u8(value);
    1
}

// XOR A, C
fn xor_a9(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_xor_u8(value);
    1
}

// XOR A, D
fn xor_aa(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_xor_u8(value);
    1
}

// XOR A, E
fn xor_ab(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_xor_u8(value);
    1
}

// XOR A, H
fn xor_ac(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_xor_u8(value);
    1
}

// XOR A, L
fn xor_ad(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_xor_u8(value);
    1
}

// XOR A, (HL)
fn xor_ae(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_xor_u8(value);
    2
}

// XOR A, A
fn xor_af(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_xor_u8(value);
    1
}

// OR A, B
fn or_b0(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_or_u8(value);
    1
}

// OR A, C
fn or_b1(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_or_u8(value);
    1
}

// OR A, D
fn or_b2(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_or_u8(value);
    1
}

// OR A, E
fn or_b3(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_or_u8(value);
    1
}

// OR A, H
fn or_b4(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_or_u8(value);
    1
}

// OR A, L
fn or_b5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_or_u8(value);
    1
}

// OR A, (HL)
fn or_b6(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_or_u8(value);
    2
}

// OR A, A
fn or_b7(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_or_u8(value);
    1
}

// CP A, B
fn cp_b8(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::B);
    cpu.a_cp_u8(value);
    1
}

// CP A, C
fn cp_b9(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::C);
    cpu.a_cp_u8(value);
    1
}

// CP A, D
fn cp_ba(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::D);
    cpu.a_cp_u8(value);
    1
}

// CP A, E
fn cp_bb(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::E);
    cpu.a_cp_u8(value);
    1
}

// CP A, H
fn cp_bc(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::H);
    cpu.a_cp_u8(value);
    1
}

// CP A, L
fn cp_bd(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::L);
    cpu.a_cp_u8(value);
    1
}

// CP A, (HL)
fn cp_be(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    let value = cpu.read_ram(address);
    cpu.a_cp_u8(value);
    2
}

// CP A, A
fn cp_bf(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register(Register::A);
    cpu.a_cp_u8(value);
    1
}

// RET NZ
fn ret_c0(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    if !cpu.get_flag(Flag::Z) {
        cpu.set_pc(address);
        5
    } else {
        2
    }
}

// POP BC
fn pop_c1(cpu: &mut Cpu) -> u8 {
    let value = cpu.pop();
    cpu.set_register_pair(RegisterPair::BC, value);
    3
}

// JP NZ, u16
fn jp_c2(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if !cpu.get_flag(Flag::Z) {
        cpu.set_pc(address);
        4
    } else {
        3
    }
}

// JP u16
fn jp_c3(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    cpu.set_pc(address);
    4
}

// CALL NZ, u16
fn call_c4(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if !cpu.get_flag(Flag::Z) {
        cpu.push(cpu.get_pc());
        cpu.set_pc(address);
        6
    } else {
        3
    }
}

// PUSH BC
fn push_c5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register_pair(RegisterPair::BC);
    cpu.push(value);
    4
}

// ADD A, u8
fn add_c6(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_add_u8(value, false);
    2
}

// RST 00h
fn rst_c7(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0000);
    4
}

// RET Z
fn ret_c8(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    if cpu.get_flag(Flag::Z) {
        cpu.set_pc(address);
        5
    } else {
        2
    }
}

// RET
fn ret_c9(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    cpu.set_pc(address);
    4
}

// JP Z, u16
fn jp_ca(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if cpu.get_flag(Flag::Z) {
        cpu.set_pc(address);
        4
    } else {
        3
    }
}

// CALL Z, u16
fn call_cc(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if cpu.get_flag(Flag::Z) {
        cpu.push(cpu.get_pc());
        cpu.set_pc(address);
        6
    } else {
        3
    }
}

// CALL u16
fn call_cd(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    cpu.push(cpu.get_pc());
    cpu.set_pc(address);
    6
}

// ADC A, u8
fn adc_ce(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_add_u8(value, true);
    2
}

// RST 08h
fn rst_cf(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0008);
    4
}

// RET NC
fn ret_d0(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    if !cpu.get_flag(Flag::C) {
        cpu.set_pc(address);
        5
    } else {
        2
    }
}

// POP DE
fn pop_d1(cpu: &mut Cpu) -> u8 {
    let value = cpu.pop();
    cpu.set_register_pair(RegisterPair::DE, value);
    3
}

// JP NC, u16
fn jp_d2(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if !cpu.get_flag(Flag::C) {
        cpu.set_pc(address);
        4
    } else {
        3
    }
}

// CALL NC, u16
fn call_d4(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if !cpu.get_flag(Flag::C) {
        cpu.push(cpu.get_pc());
        cpu.set_pc(address);
        6
    } else {
        3
    }
}

// PUSH DE
fn push_d5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register_pair(RegisterPair::DE);
    cpu.push(value);
    4
}

// SUB A, u8
fn sub_d6(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_sub_u8(value, false);
    2
}

// RST 10h
fn rst_d7(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0010);
    4
}

// RET C
fn ret_d8(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    if cpu.get_flag(Flag::C) {
        cpu.set_pc(address);
        5
    } else {
        2
    }
}

// RETI
fn reti_d9(cpu: &mut Cpu) -> u8 {
    let address = cpu.pop();
    cpu.set_pc(address);
    cpu.set_interupt(true);
    4
}

// JP C, u16
fn jp_da(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if cpu.get_flag(Flag::C) {
        cpu.set_pc(address);
        4
    } else {
        3
    }
}

// CALL C, u16
fn call_dc(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    if cpu.get_flag(Flag::C) {
        cpu.push(cpu.get_pc());
        cpu.set_pc(address);
        6
    } else {
        3
    }
}

// SBC A, u8
fn sbc_de(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_sub_u8(value, true);
    2
}

// RST 18h
fn rst_df(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0018);
    4
}

// LD (FF00+u8), A
fn ld_e0(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as u16;
    let address = 0xFF00 + offset;
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    3
}

// POP HL
fn pop_e1(cpu: &mut Cpu) -> u8 {
    let value = cpu.pop();
    cpu.set_register_pair(RegisterPair::HL, value);
    3
}

// PUSH HL
fn push_e5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register_pair(RegisterPair::HL);
    cpu.push(value);
    4
}

// LD (FF00+C), A
fn ld_e2(cpu: &mut Cpu) -> u8 {
    let offset = cpu.get_register(Register::C) as u16;
    let address = 0xFF00 + offset;
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    2
}

// AND A, u8
fn and_e6(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_and_u8(value);
    2
}

// RST 20h
fn rst_e7(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0020);
    4
}

// ADD SP, i8
fn add_e8(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch() as i8 as i16 as u16;
    let sp = cpu.get_register_pair(RegisterPair::SP);
    let result = sp.wrapping_add(value);
    let set_c = check_c_carry_u8(sp.low_byte(), value.low_byte());
    let set_h = check_h_carry_u8(sp.low_byte(), value.low_byte());

    cpu.set_register_pair(RegisterPair::SP, result);
    cpu.set_flag(Flag::Z, false);
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::H, set_h);
    cpu.set_flag(Flag::C, set_c);
    4
}

// JP HL
fn jp_e9(cpu: &mut Cpu) -> u8 {
    let address = cpu.get_register_pair(RegisterPair::HL);
    cpu.set_pc(address);
    1
}

// LD (u16), A
fn ld_ea(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    let value = cpu.get_register(Register::A);
    cpu.write_ram(address, value);
    4
}

// XOR A, u8 
fn xor_ee(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_xor_u8(value);
    2
}

// RST 28h
fn rst_ef(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0028);
    4
}

// LD A, (FF00+u8)
fn ld_f0(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as u16;
    let address = 0xFF00 + offset;
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    3
}

// POP AF
fn pop_f1(cpu: &mut Cpu) -> u8 {
    let value = cpu.pop();
    cpu.set_register_pair(RegisterPair::AF, value);
    3
}

// LD A, (FF00+C)
fn ld_f2(cpu: &mut Cpu) -> u8 {
    let offset = cpu.get_register(Register::C) as u16;
    let address = 0xFF00 + offset;
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    2
}

// DI
fn di_f3(cpu: &mut Cpu) -> u8 {
    cpu.set_interupt(false);
    1
}

// PUSH AF
fn push_f5(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register_pair(RegisterPair::AF);
    cpu.push(value);
    4
}

// OR A, u8 
fn or_f6(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_or_u8(value);
    2
}

// RST 30h
fn rst_f7(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0030);
    4
}

// LD HL, SP+i8
fn ld_f8(cpu: &mut Cpu) -> u8 {
    let offset = cpu.fetch() as i8 as i16 as u16;
    let sp = cpu.get_register_pair(RegisterPair::SP);
    let set_c = check_c_carry_u8(sp.low_byte(), offset.low_byte());
    let set_h = check_h_carry_u8(sp.low_byte(), offset.low_byte());

    cpu.set_register_pair(RegisterPair::HL, offset.wrapping_add(sp));
    cpu.set_flag(Flag::Z, false);
    cpu.set_flag(Flag::N, false);
    cpu.set_flag(Flag::C, set_c);
    cpu.set_flag(Flag::H, set_h);
    3
}

// LD SP, HL
fn ld_f9(cpu: &mut Cpu) -> u8 {
    let value = cpu.get_register_pair(RegisterPair::HL);
    cpu.set_register_pair(RegisterPair::SP, value);
    2
}

// LD A, (u16)
fn ld_fa(cpu: &mut Cpu) -> u8 {
    let address = cpu.fetch_u16();
    let value = cpu.read_ram(address);
    cpu.set_register(Register::A, value);
    4
}

// EI
fn ei_fb(cpu: &mut Cpu) -> u8 {
    cpu.set_interupt(true);
    1
}

// CP A, u8
fn cp_fe(cpu: &mut Cpu) -> u8 {
    let value = cpu.fetch();
    cpu.a_cp_u8(value);
    2
}

// RST 38h
fn rst_ff(cpu: &mut Cpu) -> u8 {
    cpu.push(cpu.get_pc());
    cpu.set_pc(0x0038);
    4
}