# Intel 8080 Emulator

A Rust-based Intel 8080 microprocessor emulator with cycle-accurate instruction execution and comprehensive instruction set support. Includes zasm assembler for compiling assembly source files.

## Features

- **Complete Intel 8080 instruction set**: All 78 opcodes implemented
- **Cycle-accurate execution**: Instructions return actual cycle counts
- **Flexible memory bus**: Abstracted bus interface for different memory types
- **Comprehensive flag support**: Full PSW (Program Status Word) implementation
- **Debug output**: CPU state display with all registers and flags
- **Demo binary**: Run assembled Intel 8080 programs from .rom files
- **Built-in assembler**: Includes zasm assembler for compiling .a80 assembly files

## Quick Start

### Build
```bash
cargo build --release
```

### Assemble Programs
```bash
# Assemble .a80 source files (zasm included in project)
./zasm/zasm programs/example.a80
```

### Run a ROM File
```bash
cargo run --bin intel8080-demo programs/example.rom
```

### Run Tests
```bash
cargo test
```

## Architecture

The emulator is organized into modular components:

- `src/cpu.rs` - CPU struct and core register operations
- `src/flags.rs` - Flag register and PSW handling
- `src/bus.rs` - Memory bus abstraction and SimpleBus implementation
- `src/opcodes/` - Opcode execution by category:
  - `decode.rs` - Main decoder and execution dispatcher
  - `data.rs` - Data movement instructions
  - `arithmetic.rs` - Arithmetic operations
  - `logic.rs` - Logical operations
  - `branch.rs` - Control flow instructions
  - `stack_io.rs` - Stack and I/O operations

## Assembler Integration

This project includes the **zasm assembler** ([GitHub repo](https://github.com/Megatokio/zasm)) for compiling Intel 8080 assembly source files:

```bash
# Assemble assembly source to ROM binary
./zasm/zasm source.a80

# Produces source.rom for execution
cargo run --bin intel8080-demo source.rom
```

### Assembly Workflow
1. Write Intel 8080 assembly in `.a80` files
2. Use `./zasm/zasm` to assemble to `.rom` binary
3. Run the binary with the emulator
4. See `programs/example.a80` for reference implementation

## CPU Features

### Register Set
- **General Purpose**: A, B, C, D, E, H, L
- **Program Counter**: PC
- **Stack Pointer**: SP
- **Flags**: S (Sign), Z (Zero), AC (Aux Carry), P (Parity), CY (Carry)

### Instruction Categories
- Data Movement: `MOV`, `MVI`, `LDA`, `STA`, etc.
- Arithmetic: `ADD`, `SUB`, `INR`, `DCR`, etc.
- Logical: `ANA`, `ORA`, `XRA`, etc.
- Branch: `JMP`, `JZ`, `JNZ`, `CALL`, `RET`, etc.
- Stack/I/O: `PUSH`, `POP`, `XTHL`, etc.

## Usage Examples

### Running Programs
```bash
# Basic usage
cargo run --bin intel8080-demo path/to/program.rom

# With error handling
cargo run --bin intel8080-demo programs/example.rom
```

### Expected Output
```
A:66 B:AB C:A9 D:AB E:A9 H:DD L:EE SP:0200 PC:0126 F[S1 Z0 A0 P1 C0]
```

## Development

### Code Style
- Follow standard Rust formatting (`cargo fmt`)
- Run clippy for linting (`cargo clippy`)
- Comprehensive test coverage in `src/tests.rs`

### Adding New Features
1. Implement opcode handlers in appropriate category file
2. Add decoder case to `opcodes/decode.rs`
3. Add tests to `src/tests.rs`
4. Ensure cycle counts match Intel 8080 specifications

### Testing
```bash
# Run all tests
cargo test

# Run specific test with output
cargo test test_add_simple -- --nocapture

# Check formatting and linting
cargo fmt && cargo clippy
```

## Example Programs

### Simple Test Program
```assembly
; Loads 5 into A, 3 into B, adds them, then halts
        ORG 0100H
        MVI A, 05H    ; Load 5 into A
        MVI B, 03H    ; Load 3 into B  
        ADD B         ; A = A + B
        HLT           ; Halt (A should be 8)
```

### Assembly and Execution Workflow
```bash
# 1. Write assembly code (see programs/example.a80)
# 2. Assemble to ROM
./zasm/zasm programs/example.a80
# 3. Run the assembled program
cargo run --bin intel8080-demo programs/example.rom
```

### Full Register Demonstration
See `programs/example.a80` for a comprehensive test that exercises all registers and major instruction categories.

## Technical Details

### Memory Layout
- Programs typically start at `0x0100` (CP/M convention)
- Stack grows downward from user-specified location
- Memory access through abstracted bus interface

### Assembly Workflow
- Write assembly source in `.a80` files
- Assemble using included zasm: `./zasm/zasm source.a80`
- Produces `.rom` binary file for execution
- zasm assembler from https://github.com/Megatokio/zasm

### Flag Handling
- Status flags calculated per Intel 8080 specifications
- Auxiliary carry for BCD arithmetic
- Parity calculated across all 8 bits
- All conditional branches based on flag states

### Error Handling
- Invalid opcodes panic with opcode and PC information
- File I/O errors provide clear diagnostic messages
- Assembly-time verification by your assembler

## Compatibility

This emulator aims for cycle-accurate Intel 8080 behavior. It does not implement undocumented behavior or instructions outside the official 8080 specification.

### Included Tools
- **zasm assembler**: Version from https://github.com/Megatokio/zasm (see zasm/ subdirectory)

## License

MIT License - see [LICENSE](LICENSE) file for details.

Copyright (c) 2026 Andrew S Erwin

## Contributing

Contributions welcome! Please:
1. Follow existing code style and patterns
2. Add tests for new functionality
3. Ensure all tests pass before submitting
4. Run formatting and linting tools