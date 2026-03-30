use crate::{Cpu8080, SimpleBus};

#[test]
fn test_add_simple() {
    let mut cpu = Cpu8080::new();
    let mut bus = SimpleBus::default();

    let program = [
        0x3E, 0x05, // MVI A,05
        0x06, 0x03, // MVI B,03
        0x80, // ADD B
        0x76, // HLT
    ];

    cpu.load(&mut bus, 0x0000, &program);

    while !cpu.halted {
        cpu.step(&mut bus);
    }

    assert_eq!(cpu.a, 0x08);
    assert!(!cpu.flags.z);
    assert!(!cpu.flags.cy);
}

#[test]
fn test_jz_taken() {
    let mut cpu = Cpu8080::new();
    let mut bus = SimpleBus::default();

    let program = [
        0x3E, 0x00, // MVI A,00
        0xB7, // ORA A
        0xCA, 0x09, 0x00, // JZ 0009 (jump past HLT to MVI A,42)
        0x3E, 0x01, // MVI A,01
        0x76, // HLT
        0x3E, 0x42, // MVI A,42
        0x76, // HLT
    ];

    cpu.load(&mut bus, 0x0000, &program);

    while !cpu.halted {
        cpu.step(&mut bus);
    }

    assert_eq!(cpu.a, 0x42);
}

#[test]
fn test_push_pop_b() {
    let mut cpu = Cpu8080::new();
    let mut bus = SimpleBus::default();

    cpu.sp = 0x1000;
    cpu.b = 0x12;
    cpu.c = 0x34;

    let program = [
        0xC5, // PUSH B
        0x01, 0x00, 0x00, // LXI B,0000
        0xC1, // POP B
        0x76, // HLT
    ];

    cpu.load(&mut bus, 0x0000, &program);

    while !cpu.halted {
        cpu.step(&mut bus);
    }
    assert_eq!(cpu.b, 0x12);
    assert_eq!(cpu.c, 0x34);
    assert_eq!(cpu.sp, 0x1000);
}
