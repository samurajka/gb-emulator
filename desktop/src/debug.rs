use std::io::*;
use std::cmp::min;

use gb_core::cpu::*;

pub struct Debugger {
    debugging: bool,
    breakpoints: Vec<u16>
}

impl Debugger {
    pub fn new() -> Self {
        Self {
            debugging: false,
            breakpoints: Vec::new(),
        }
    }

    pub fn debugloop(&mut self, gb: &mut Cpu) -> bool {
        loop {
            print!("(gdb) ");
            stdout().flush().unwrap();

            let mut input = String::new();
            let stdin = stdin();
            stdin.read_line(&mut input).expect("Unable to parse user input");
            trim_newline(&mut input);
            let words: Vec<&str> = input.split(' ').collect();

            match words[0] {
                "b" | "bp" | "breakpoint" => {
                    let address = parse_address(words[1]);
                    self.add_breakpoint(address);
                },
                "c" | "continue" => {
                    self.debugging = false;
                    return false;
                },
                "d" => {
                    let address = parse_address(words[1]);
                    self.remove_breakpoint(address);
                },
                "l" | "list" => {
                    self.print_breakpoints();
                },
                "n" | "next" => {
                    gb.tick();
                    println!("PC: 0x{:04x}", gb.get_pc());
                }
                "p" | "print-ram" | "ram" => {
                    let address = parse_address(words[1]);
                    self.print_ram(&gb, address);
                },
                "q" | "quit" => {
                    return true;
                },
                "reg" | "print-reg" => {
                    self.print_registers(&gb);
                }
                _ => {
                    println!("Unknown command");
                }
            }
        }
    }

    fn add_breakpoint(&mut self, bp: Option<u16>) {
        if let Some(address) = bp{
            if !self.breakpoints.contains(&address) {
                self.breakpoints.push(address);
            } else {
                println!("Breakpoint already exists");
            }
        }
    }

    fn remove_breakpoint(&mut self, bp: Option<u16>) {
        if let Some(address) = bp {
            for i in 0..self.breakpoints.len() {
                if self.breakpoints[i] == address {
                    self.breakpoints.remove(i);
                    break;
                }
            }
            println!("Breakpoint not found");
        }
    }

    fn print_breakpoints(&self) {
        if self.breakpoints.is_empty() {
            println!("There are no set breakpoints");
            return;
        }
        let mut output = "breakpoints:".to_string();
        for bp in &self.breakpoints {
            output = format!("{} 0x{:04x}", output, bp);
        }
        println!("{}", output);
    }

    fn print_ram(&self, gb: &Cpu, mem: Option<u16>) {
        if let Some(address) = mem {
            let end = min(address + 16, 0xFFFF);
            let mut output = String::new();
            for i in address..end {
                let value = gb.read_ram(i);
                output = format!("{} {:02x}", output, value);
            }
            println!("0x{:04x}: {}", address, output);
        }
    }

    fn print_registers(&self, gb: &Cpu) {
        let mut output = format!("PC: 0x{:04x}\n", gb.get_pc());
        output = format!("{}SP: 0x{:04x}\n", output, gb.get_register_pair(RegisterPair::SP));
        output = format!("{}AF: 0x{:04x}\n", output, gb.get_register_pair(RegisterPair::AF));
        output = format!("{}BC: 0x{:04x}\n", output, gb.get_register_pair(RegisterPair::BC));
        output = format!("{}DE: 0x{:04x}\n", output, gb.get_register_pair(RegisterPair::DE));
        output = format!("{}HL: 0x{:04x}\n", output, gb.get_register_pair(RegisterPair::HL));
        println!("{}", output);
    }
}

fn trim_newline(s: &mut String) {
    if s.ends_with('\n') {
        s.pop();
        if s.ends_with('\r') {
            s.pop();
        }
    }
}

fn parse_address(input: &str) -> Option<u16> {
    let hex = u16::from_str_radix(input, 16);
    if let Ok(address) = hex {
        Some(address)
    } else {
        None
    }
}