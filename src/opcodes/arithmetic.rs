use crate::bus::Bus;
use crate::cpu::Cpu8080;

impl Cpu8080 {
    fn add_to_a(&mut self, value: u8, carry_in: bool) {
        let c = if carry_in && self.flags.cy {
            1u16
        } else {
            0u16
        };
        let result = self.a as u16 + value as u16 + c;
        let out = result as u8;

        self.flags.cy = result > 0xFF;
        self.flags.ac = ((self.a & 0x0F) as u16 + (value & 0x0F) as u16 + c) > 0x0F;
        self.a = out;
        self.set_szp(out);
    }

    fn sub_from_a(&mut self, value: u8, borrow_in: bool, store: bool) {
        let b = if borrow_in && self.flags.cy {
            1u16
        } else {
            0u16
        };
        let a = self.a as u16;
        let result = a.wrapping_sub(value as u16 + b);
        let out = result as u8;

        self.flags.cy = a < (value as u16 + b);
        self.flags.ac = (self.a & 0x0F) < ((value & 0x0F).wrapping_add(b as u8));
        self.set_szp(out);

        if store {
            self.a = out;
        }
    }

    fn inr(&mut self, value: u8) -> u8 {
        let out = value.wrapping_add(1);
        self.flags.ac = (value & 0x0F) + 1 > 0x0F;
        self.set_szp(out);
        out
    }

    fn dcr(&mut self, value: u8) -> u8 {
        let out = value.wrapping_sub(1);
        self.flags.ac = (value & 0x0F) == 0;
        self.set_szp(out);
        out
    }

    fn dad(&mut self, value: u16) {
        let result = self.hl() as u32 + value as u32;
        self.flags.cy = result > 0xFFFF;
        self.set_hl(result as u16);
    }

    fn cmp(&mut self, value: u8) {
        self.sub_from_a(value, false, false);
    }

    fn daa(&mut self) {
        let mut correction = 0u8;
        let mut set_cy = self.flags.cy;

        if self.flags.ac || (self.a & 0x0F) > 9 {
            correction |= 0x06;
        }
        if self.flags.cy || self.a > 0x99 {
            correction |= 0x60;
            set_cy = true;
        }

        self.flags.ac = ((self.a & 0x0F) + (correction & 0x0F)) > 0x0F;
        self.a = self.a.wrapping_add(correction);
        self.flags.cy = set_cy;
        self.set_szp(self.a);
    }

    fn exec_inr_dcr<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => {
                let r = (opcode >> 3) & 0x07;
                let v = self.read_reg(bus, r);
                let out = self.inr(v);
                self.write_reg(bus, r, out);
                Some(if r == 6 { 10 } else { 5 })
            }
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => {
                let r = (opcode >> 3) & 0x07;
                let v = self.read_reg(bus, r);
                let out = self.dcr(v);
                self.write_reg(bus, r, out);
                Some(if r == 6 { 10 } else { 5 })
            }
            _ => None,
        }
    }

    fn exec_dad(&mut self, opcode: u8) -> Option<u32> {
        let value = match opcode {
            0x09 => self.bc(),
            0x19 => self.de(),
            0x29 => self.hl(),
            0x39 => self.sp,
            _ => return None,
        };
        self.dad(value);
        Some(10)
    }

    fn exec_accum_arith<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x80..=0x87 => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.add_to_a(v, false);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0x88..=0x8F => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.add_to_a(v, true);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0x90..=0x97 => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.sub_from_a(v, false, true);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0x98..=0x9F => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.sub_from_a(v, true, true);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0xB8..=0xBF => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.cmp(v);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            _ => None,
        }
    }

    fn exec_immediate_arith<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC6 => {
                let d8 = self.fetch8(bus);
                self.add_to_a(d8, false);
                Some(7)
            }
            0xCE => {
                let d8 = self.fetch8(bus);
                self.add_to_a(d8, true);
                Some(7)
            }
            0xD6 => {
                let d8 = self.fetch8(bus);
                self.sub_from_a(d8, false, true);
                Some(7)
            }
            0xDE => {
                let d8 = self.fetch8(bus);
                self.sub_from_a(d8, true, true);
                Some(7)
            }
            0xFE => {
                let d8 = self.fetch8(bus);
                self.cmp(d8);
                Some(7)
            }
            0x27 => {
                self.daa();
                Some(4)
            }
            _ => None,
        }
    }

    pub(crate) fn exec_arithmetic<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        self.exec_inr_dcr(bus, opcode)
            .or_else(|| self.exec_dad(opcode))
            .or_else(|| self.exec_accum_arith(bus, opcode))
            .or_else(|| self.exec_immediate_arith(bus, opcode))
    }
}
