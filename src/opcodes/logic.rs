use crate::bus::Bus;
use crate::cpu::Cpu8080;

impl Cpu8080 {
    fn ana(&mut self, value: u8) {
        self.a &= value;
        self.flags.cy = false;
        self.flags.ac = true;
        self.set_szp(self.a);
    }

    fn xra(&mut self, value: u8) {
        self.a ^= value;
        self.flags.cy = false;
        self.flags.ac = false;
        self.set_szp(self.a);
    }

    fn ora(&mut self, value: u8) {
        self.a |= value;
        self.flags.cy = false;
        self.flags.ac = false;
        self.set_szp(self.a);
    }

    fn exec_rotates(&mut self, opcode: u8) -> Option<u32> {
        match opcode {
            0x07 => {
                let msb = self.a & 0x80 != 0;
                self.a = (self.a << 1) | if msb { 1 } else { 0 };
                self.flags.cy = msb;
                Some(4)
            }
            0x0F => {
                let lsb = self.a & 0x01 != 0;
                self.a = (self.a >> 1) | if lsb { 0x80 } else { 0 };
                self.flags.cy = lsb;
                Some(4)
            }
            0x17 => {
                let old_cy = self.flags.cy;
                self.flags.cy = self.a & 0x80 != 0;
                self.a = (self.a << 1) | if old_cy { 1 } else { 0 };
                Some(4)
            }
            0x1F => {
                let old_cy = self.flags.cy;
                self.flags.cy = self.a & 0x01 != 0;
                self.a = (self.a >> 1) | if old_cy { 0x80 } else { 0 };
                Some(4)
            }
            _ => None,
        }
    }

    fn exec_accum_control(&mut self, opcode: u8) -> Option<u32> {
        match opcode {
            0x2F => {
                self.a = !self.a;
                Some(4)
            }
            0x37 => {
                self.flags.cy = true;
                Some(4)
            }
            0x3F => {
                self.flags.cy = !self.flags.cy;
                Some(4)
            }
            _ => None,
        }
    }

    fn exec_reg_logic<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xA0..=0xA7 => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.ana(v);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0xA8..=0xAF => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.xra(v);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            0xB0..=0xB7 => {
                let v = self.read_reg(bus, opcode & 0x07);
                self.ora(v);
                Some(if opcode & 0x07 == 6 { 7 } else { 4 })
            }
            _ => None,
        }
    }

    fn exec_imm_logic<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xE6 => {
                let d8 = self.fetch8(bus);
                self.ana(d8);
                Some(7)
            }
            0xEE => {
                let d8 = self.fetch8(bus);
                self.xra(d8);
                Some(7)
            }
            0xF6 => {
                let d8 = self.fetch8(bus);
                self.ora(d8);
                Some(7)
            }
            _ => None,
        }
    }

    pub(crate) fn exec_logic<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        self.exec_rotates(opcode)
            .or_else(|| self.exec_accum_control(opcode))
            .or_else(|| self.exec_reg_logic(bus, opcode))
            .or_else(|| self.exec_imm_logic(bus, opcode))
    }
}
