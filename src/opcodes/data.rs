use crate::bus::Bus;
use crate::cpu::Cpu8080;

impl Cpu8080 {
    fn exec_lxi<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x01 => {
                let d16 = self.fetch16(bus);
                self.set_bc(d16);
                Some(10)
            }
            0x11 => {
                let d16 = self.fetch16(bus);
                self.set_de(d16);
                Some(10)
            }
            0x21 => {
                let d16 = self.fetch16(bus);
                self.set_hl(d16);
                Some(10)
            }
            0x31 => {
                let d16 = self.fetch16(bus);
                self.sp = d16;
                Some(10)
            }
            _ => None,
        }
    }

    fn exec_ldax_stax<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x02 => {
                bus.mem_write(self.bc(), self.a);
                Some(7)
            }
            0x12 => {
                bus.mem_write(self.de(), self.a);
                Some(7)
            }
            0x0A => {
                self.a = bus.mem_read(self.bc());
                Some(7)
            }
            0x1A => {
                self.a = bus.mem_read(self.de());
                Some(7)
            }
            _ => None,
        }
    }

    fn exec_inx_dcx(&mut self, opcode: u8) -> Option<u32> {
        match opcode {
            0x03 => self.set_bc(self.bc().wrapping_add(1)),
            0x13 => self.set_de(self.de().wrapping_add(1)),
            0x23 => self.set_hl(self.hl().wrapping_add(1)),
            0x33 => self.sp = self.sp.wrapping_add(1),
            0x0B => self.set_bc(self.bc().wrapping_sub(1)),
            0x1B => self.set_de(self.de().wrapping_sub(1)),
            0x2B => self.set_hl(self.hl().wrapping_sub(1)),
            0x3B => self.sp = self.sp.wrapping_sub(1),
            _ => return None,
        }
        Some(5)
    }

    fn exec_mvi<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x36 | 0x3E => {
                let d8 = self.fetch8(bus);
                let r = (opcode >> 3) & 0x07;
                self.write_reg(bus, r, d8);
                Some(if r == 6 { 10 } else { 7 })
            }
            _ => None,
        }
    }

    fn exec_direct_mem<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0x22 => {
                let addr = self.fetch16(bus);
                bus.mem_write(addr, self.l);
                bus.mem_write(addr.wrapping_add(1), self.h);
                Some(16)
            }
            0x2A => {
                let addr = self.fetch16(bus);
                self.l = bus.mem_read(addr);
                self.h = bus.mem_read(addr.wrapping_add(1));
                Some(16)
            }
            0x32 => {
                let addr = self.fetch16(bus);
                bus.mem_write(addr, self.a);
                Some(13)
            }
            0x3A => {
                let addr = self.fetch16(bus);
                self.a = bus.mem_read(addr);
                Some(13)
            }
            _ => None,
        }
    }

    fn exec_mov<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        if !(0x40..=0x7F).contains(&opcode) || opcode == 0x76 {
            return None;
        }

        let dst = (opcode >> 3) & 0x07;
        let src = opcode & 0x07;
        let v = self.read_reg(bus, src);
        self.write_reg(bus, dst, v);
        Some(if dst == 6 || src == 6 { 7 } else { 5 })
    }

    fn exec_exchange<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xE3 => {
                let lo = bus.mem_read(self.sp);
                let hi = bus.mem_read(self.sp.wrapping_add(1));
                bus.mem_write(self.sp, self.l);
                bus.mem_write(self.sp.wrapping_add(1), self.h);
                self.l = lo;
                self.h = hi;
                Some(18)
            }
            0xE9 => {
                self.pc = self.hl();
                Some(5)
            }
            0xEB => {
                std::mem::swap(&mut self.d, &mut self.h);
                std::mem::swap(&mut self.e, &mut self.l);
                Some(5)
            }
            0xF9 => {
                self.sp = self.hl();
                Some(5)
            }
            _ => None,
        }
    }

    pub(crate) fn exec_data<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        if let Some(cycles) = self.exec_lxi(bus, opcode) {
            return Some(cycles);
        }
        if let Some(cycles) = self.exec_ldax_stax(bus, opcode) {
            return Some(cycles);
        }
        if let Some(cycles) = self.exec_inx_dcx(opcode) {
            return Some(cycles);
        }
        if let Some(cycles) = self.exec_mvi(bus, opcode) {
            return Some(cycles);
        }
        if let Some(cycles) = self.exec_direct_mem(bus, opcode) {
            return Some(cycles);
        }
        if let Some(cycles) = self.exec_mov(bus, opcode) {
            return Some(cycles);
        }
        self.exec_exchange(bus, opcode)
    }
}
