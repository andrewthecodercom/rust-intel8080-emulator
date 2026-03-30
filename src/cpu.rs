use crate::bus::Bus;
use crate::flags::Flags;
use std::fmt;

#[derive(Default)]
pub struct Cpu8080 {
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,

    pub sp: u16,
    pub pc: u16,

    pub flags: Flags,
    pub inte: bool,
    pub halted: bool,
    pub cycles: u64,
}

impl fmt::Debug for Cpu8080 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "A:{:02X} B:{:02X} C:{:02X} D:{:02X} E:{:02X} H:{:02X} L:{:02X} SP:{:04X} PC:{:04X} F[S{} Z{} A{} P{} C{}]",
            self.a,
            self.b,
            self.c,
            self.d,
            self.e,
            self.h,
            self.l,
            self.sp,
            self.pc,
            self.flags.s as u8,
            self.flags.z as u8,
            self.flags.ac as u8,
            self.flags.p as u8,
            self.flags.cy as u8
        )
    }
}

impl Cpu8080 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn load<B: Bus>(&mut self, bus: &mut B, start: u16, data: &[u8]) {
        for (i, &byte) in data.iter().enumerate() {
            bus.mem_write(start.wrapping_add(i as u16), byte);
        }
        self.pc = start;
    }

    pub fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | self.c as u16
    }

    pub fn de(&self) -> u16 {
        ((self.d as u16) << 8) | self.e as u16
    }

    pub fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | self.l as u16
    }

    pub fn set_bc(&mut self, v: u16) {
        self.b = (v >> 8) as u8;
        self.c = v as u8;
    }

    pub fn set_de(&mut self, v: u16) {
        self.d = (v >> 8) as u8;
        self.e = v as u8;
    }

    pub fn set_hl(&mut self, v: u16) {
        self.h = (v >> 8) as u8;
        self.l = v as u8;
    }

    pub fn fetch8<B: Bus>(&mut self, bus: &B) -> u8 {
        let v = bus.mem_read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    pub fn fetch16<B: Bus>(&mut self, bus: &B) -> u16 {
        let lo = self.fetch8(bus) as u16;
        let hi = self.fetch8(bus) as u16;
        (hi << 8) | lo
    }

    pub fn push<B: Bus>(&mut self, bus: &mut B, value: u16) {
        let hi = (value >> 8) as u8;
        let lo = value as u8;
        self.sp = self.sp.wrapping_sub(1);
        bus.mem_write(self.sp, hi);
        self.sp = self.sp.wrapping_sub(1);
        bus.mem_write(self.sp, lo);
    }

    pub fn pop<B: Bus>(&mut self, bus: &B) -> u16 {
        let lo = bus.mem_read(self.sp) as u16;
        let hi = bus.mem_read(self.sp.wrapping_add(1)) as u16;
        self.sp = self.sp.wrapping_add(2);
        (hi << 8) | lo
    }

    pub fn set_szp(&mut self, v: u8) {
        self.flags.z = v == 0;
        self.flags.s = v & 0x80 != 0;
        self.flags.p = Flags::parity(v);
    }

    pub fn read_reg<B: Bus>(&self, bus: &B, code: u8) -> u8 {
        match code & 0x07 {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            6 => bus.mem_read(self.hl()),
            7 => self.a,
            _ => unreachable!(),
        }
    }

    pub fn write_reg<B: Bus>(&mut self, bus: &mut B, code: u8, value: u8) {
        match code & 0x07 {
            0 => self.b = value,
            1 => self.c = value,
            2 => self.d = value,
            3 => self.e = value,
            4 => self.h = value,
            5 => self.l = value,
            6 => bus.mem_write(self.hl(), value),
            7 => self.a = value,
            _ => unreachable!(),
        }
    }

    pub fn cond(&self, code: u8) -> bool {
        match code {
            0 => !self.flags.z,
            1 => self.flags.z,
            2 => !self.flags.cy,
            3 => self.flags.cy,
            4 => !self.flags.p,
            5 => self.flags.p,
            6 => !self.flags.s,
            7 => self.flags.s,
            _ => unreachable!(),
        }
    }

    pub fn interrupt<B: Bus>(&mut self, bus: &mut B, opcode: u8) {
        if self.inte {
            self.inte = false;
            self.halted = false;
            self.push(bus, self.pc);
            self.pc = match opcode {
                0xC7 => 0x00,
                0xCF => 0x08,
                0xD7 => 0x10,
                0xDF => 0x18,
                0xE7 => 0x20,
                0xEF => 0x28,
                0xF7 => 0x30,
                0xFF => 0x38,
                _ => 0x00,
            };
        }
    }
}
