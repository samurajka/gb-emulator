use crate::utils::*;

const BG_PRIORITY_BIT: u8   = 7;
const Y_FLIP_BIT: u8        = 6;
const X_FLIP_BIT: u8        = 5;
const PALETTE_BIT: u8       = 4;

const Y_OFFSET: isize = 16;
const X_OFFSET: isize = 8;

#[derive(Clone, Copy)]
pub struct Sprite {
    coords: Point,
    tile_num: u8,
    bg_priority: bool,
    x_flip: bool,
    y_flip: bool,
    palette1: bool,
}

impl Sprite {
    pub fn new() -> Self {
        Self {
            coords: Point::new(0, 0),
            tile_num: 0,
            bg_priority: false,
            x_flip: false,
            y_flip: false,
            palette1: false,
        }
    }

    pub fn read_u8(&self, address: u16) -> u8 {
        let offset = address % 4;
        match offset {
            0 => {
                self.coords.y
            },
            1 => {
                self.coords.x
            },
            2 => {
                self.tile_num
            },
            3 => {
                let mut result = 0;
                result.set_bit(BG_PRIORITY_BIT, self.bg_priority);
                result.set_bit(Y_FLIP_BIT, self.y_flip);
                result.set_bit(X_FLIP_BIT, self.x_flip);
                result.set_bit(PALETTE_BIT, self.palette1);
                result
            }
            _ => { unreachable!(); }
        }
    }

    pub fn write_u8(&mut self, address: u16, value: u8) {
        let offset = address % 4;
        match offset {
            0 => {
                self.coords.y = value;
            },
            1 => {
                self.coords.x = value;
            },
            2 => {
                self.tile_num = value;
            },
            3 => {
                self.bg_priority = value.get_bit(BG_PRIORITY_BIT);
                self.y_flip = value.get_bit(Y_FLIP_BIT);
                self.x_flip = value.get_bit(X_FLIP_BIT);
                self.palette1 = value.get_bit(PALETTE_BIT);
            }
            _ => { unreachable!(); }
        }
    }


    pub fn get_bg_priority(&self) -> bool {
        self.bg_priority
    }

    pub fn get_coords(&self) -> (isize, isize) {
        (self.coords.x as isize - X_OFFSET, self.coords.y as isize - Y_OFFSET)
    }

    pub fn get_tile_num(&self) -> u8 {
        self.tile_num
    }

    pub fn is_x_flipped(&self) -> bool {
        self.x_flip
    }

    pub fn is_y_flipped(&self) -> bool {
        self.y_flip
    }

    pub fn use_palette1(&self) -> bool {
        self.palette1
    }
}