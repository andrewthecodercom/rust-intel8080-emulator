use crate::bus::Bus;
use crate::cpu::Cpu8080;

impl Cpu8080 {
    fn exec_ret<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC0 | 0xC8 | 0xD0 | 0xD8 | 0xE0 | 0xE8 | 0xF0 | 0xF8 => {
                let cond = (opcode >> 3) & 0x07;
                if self.cond(cond) {
                    self.pc = self.pop(bus);
                    Some(11)
                } else {
                    Some(5)
                }
            }
            0xC9 | 0xD9 => {
                self.pc = self.pop(bus);
                Some(10)
            }
            _ => None,
        }
    }

    fn exec_jmp<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC2 | 0xCA | 0xD2 | 0xDA | 0xE2 | 0xEA | 0xF2 | 0xFA => {
                let addr = self.fetch16(bus);
                let cond = (opcode >> 3) & 0x07;
                if self.cond(cond) {
                    self.pc = addr;
                }
                Some(10)
            }
            0xC3 | 0xCB => {
                let addr = self.fetch16(bus);
                self.pc = addr;
                Some(10)
            }
            _ => None,
        }
    }

    fn exec_call<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC4 | 0xCC | 0xD4 | 0xDC | 0xE4 | 0xEC | 0xF4 | 0xFC => {
                let addr = self.fetch16(bus);
                let cond = (opcode >> 3) & 0x07;
                if self.cond(cond) {
                    self.push(bus, self.pc);
                    self.pc = addr;
                    Some(17)
                } else {
                    Some(11)
                }
            }
            0xCD | 0xDD | 0xED | 0xFD => {
                let addr = self.fetch16(bus);
                self.push(bus, self.pc);
                self.pc = addr;
                Some(17)
            }
            _ => None,
        }
    }

    fn exec_rst<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                let n = (opcode >> 3) & 0x07;
                self.push(bus, self.pc);
                self.pc = (n as u16) * 8;
                Some(11)
            }
            _ => None,
        }
    }

    pub(crate) fn exec_branch<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        self.exec_ret(bus, opcode)
            .or_else(|| self.exec_jmp(bus, opcode))
            .or_else(|| self.exec_call(bus, opcode))
            .or_else(|| self.exec_rst(bus, opcode))
    }
}
