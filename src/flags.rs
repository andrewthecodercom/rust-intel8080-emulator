#[derive(Clone, Copy, Default, Debug)]
pub struct Flags {
    pub z: bool,
    pub s: bool,
    pub p: bool,
    pub cy: bool,
    pub ac: bool,
}

impl Flags {
    pub fn as_psw(&self) -> u8 {
        (if self.s { 0x80 } else { 0 })
            | (if self.z { 0x40 } else { 0 })
            | (if self.ac { 0x10 } else { 0 })
            | (if self.p { 0x04 } else { 0 })
            | 0x02
            | (if self.cy { 0x01 } else { 0 })
    }

    pub fn from_psw(v: u8) -> Self {
        Self {
            s: v & 0x80 != 0,
            z: v & 0x40 != 0,
            ac: v & 0x10 != 0,
            p: v & 0x04 != 0,
            cy: v & 0x01 != 0,
        }
    }

    pub fn parity(v: u8) -> bool {
        v.count_ones().is_multiple_of(2)
    }
}
