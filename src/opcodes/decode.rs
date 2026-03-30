use crate::bus::Bus;
use crate::cpu::Cpu8080;

impl Cpu8080 {
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> u32 {
        if self.halted {
            self.cycles += 4;
            return 4;
        }

        let opcode = self.fetch8(bus);

        let cycles = self
            .exec_data(bus, opcode)
            .or_else(|| self.exec_arithmetic(bus, opcode))
            .or_else(|| self.exec_logic(bus, opcode))
            .or_else(|| self.exec_branch(bus, opcode))
            .or_else(|| self.exec_stack_io(bus, opcode))
            .unwrap_or_else(|| {
                panic!(
                    "Unimplemented/invalid opcode {:02X} at {:04X}",
                    opcode,
                    self.pc.wrapping_sub(1)
                )
            });

        self.cycles += cycles as u64;
        cycles
    }
}
