pub trait Bus {
    fn mem_read(&self, addr: u16) -> u8;
    fn mem_write(&mut self, addr: u16, value: u8);

    fn io_in(&mut self, _port: u8) -> u8 {
        0
    }

    fn io_out(&mut self, _port: u8, _value: u8) {}
}

#[derive(Clone)]
pub struct SimpleBus {
    pub mem: [u8; 0x10000],
}

impl Default for SimpleBus {
    fn default() -> Self {
        Self { mem: [0; 0x10000] }
    }
}

impl Bus for SimpleBus {
    fn mem_read(&self, addr: u16) -> u8 {
        self.mem[addr as usize]
    }

    fn mem_write(&mut self, addr: u16, value: u8) {
        self.mem[addr as usize] = value;
    }
}
