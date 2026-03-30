use crate::bus::Bus;
use crate::cpu::Cpu8080;
use crate::flags::Flags;

impl Cpu8080 {
    fn exec_nop_halt(&mut self, opcode: u8) -> Option<u32> {
        match opcode {
            0x00 | 0x08 | 0x10 | 0x18 | 0x20 | 0x28 | 0x30 | 0x38 => Some(4),
            0x76 => {
                self.halted = true;
                Some(7)
            }
            _ => None,
        }
    }

    fn exec_push_pop<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xC1 | 0xD1 | 0xE1 => {
                let v = self.pop(bus);
                match opcode {
                    0xC1 => self.set_bc(v),
                    0xD1 => self.set_de(v),
                    0xE1 => self.set_hl(v),
                    _ => unreachable!(),
                }
                Some(10)
            }
            0xF1 => {
                let v = self.pop(bus);
                self.flags = Flags::from_psw(v as u8);
                self.a = (v >> 8) as u8;
                Some(10)
            }
            0xC5 | 0xD5 | 0xE5 => {
                let v = match opcode {
                    0xC5 => self.bc(),
                    0xD5 => self.de(),
                    0xE5 => self.hl(),
                    _ => unreachable!(),
                };
                self.push(bus, v);
                Some(11)
            }
            0xF5 => {
                let psw = ((self.a as u16) << 8) | self.flags.as_psw() as u16;
                self.push(bus, psw);
                Some(11)
            }
            _ => None,
        }
    }

    fn exec_io<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        match opcode {
            0xD3 => {
                let port = self.fetch8(bus);
                bus.io_out(port, self.a);
                Some(10)
            }
            0xDB => {
                let port = self.fetch8(bus);
                self.a = bus.io_in(port);
                Some(10)
            }
            _ => None,
        }
    }

    fn exec_interrupt_ctl(&mut self, opcode: u8) -> Option<u32> {
        match opcode {
            0xF3 => {
                self.inte = false;
                Some(4)
            }
            0xFB => {
                self.inte = true;
                Some(4)
            }
            _ => None,
        }
    }

    pub(crate) fn exec_stack_io<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> Option<u32> {
        self.exec_nop_halt(opcode)
            .or_else(|| self.exec_push_pop(bus, opcode))
            .or_else(|| self.exec_io(bus, opcode))
            .or_else(|| self.exec_interrupt_ctl(opcode))
    }
}
