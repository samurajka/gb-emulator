const HBLANK_LEN: usize = 204;
const VBLANK_LEN: usize = 456;
const OAM_READ_LEN: usize = 80;
const VRAM_READ_LEN: usize = 172;

const VBLANK_LINE_START: u8 = 143;
const VBLANK_LINE_END: u8 = VBLANK_LINE_START + 10;

#[derive(PartialEq, Clone, Copy)]
pub enum LcdMode {
    HBLANK,
    VBLANK,
    OAMRead,
    VRAMRead,
}

#[derive(PartialEq)]
pub enum LcdResult {
    NoAction,
    RenderFrame,
    RenderLine,
}

impl LcdMode {
    pub fn get_idx(&self) -> u8 {
        match *self {
            LcdMode::HBLANK => { 0 },
            LcdMode::VBLANK => { 1 },
            LcdMode::OAMRead => { 2 },
            LcdMode::VRAMRead => { 3 },
        }
    }
}

pub struct Lcd {
    mode: LcdMode,
    cycles: usize,
    line: u8,
}

impl Lcd {
    pub fn new() -> Self {
        Self {
            mode: LcdMode::HBLANK,
            cycles: 0,
            line: 0,
        }
    }

    pub fn get_line(&self) -> u8 {
        self.line
    }

    pub fn get_mode(&self) -> LcdMode {
        self.mode
    }

    pub fn step(&mut self, m_cycles: u8) -> LcdResult {
        self.cycles += 4 * m_cycles as usize; // 4* to convert M-Cycles to T-Cycles
        let mut result = LcdResult::NoAction;

        match self.mode {
            LcdMode::HBLANK => {
                if self.cycles >= HBLANK_LEN {
                    self.cycles -= HBLANK_LEN;
                    self.line += 1;

                    if self.line == VBLANK_LINE_START {
                        self.mode = LcdMode::VBLANK;
                        result = LcdResult::RenderFrame;
                    } else {
                        self.mode = LcdMode::OAMRead;
                    }
                }
            },
            LcdMode::VBLANK => {
                if self.cycles >= VBLANK_LEN {
                    self.cycles -= VBLANK_LEN;
                    self.line += 1;

                    if self.line > VBLANK_LINE_END {
                        self.mode = LcdMode::OAMRead;
                        self.line = 0;
                    }
                }
            },
            LcdMode::OAMRead => {
                if self.cycles >= OAM_READ_LEN {
                    self.cycles -= OAM_READ_LEN;
                    self.mode = LcdMode::VRAMRead;
                }
            }
            LcdMode::VRAMRead => {
                if self.cycles >= VRAM_READ_LEN {
                    self.cycles = 0;
                    self.mode = LcdMode::HBLANK;
                    result = LcdResult::RenderLine;
                }
            }
        }

        result
    }
}