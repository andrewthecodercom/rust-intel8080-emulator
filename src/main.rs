use intel8080::{Cpu8080, SimpleBus};
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <rom_file>", args[0]);
        process::exit(1);
    }

    let rom_path = &args[1];

    let program = match fs::read(rom_path) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("Error reading ROM file '{}': {}", rom_path, err);
            process::exit(1);
        }
    };

    let mut cpu = Cpu8080::new();
    let mut bus = SimpleBus::default();

    cpu.load(&mut bus, 0x0100, &program);

    while !cpu.halted {
        cpu.step(&mut bus);
    }

    println!("{:?}", cpu);
}
