# Hack Assembler in Rust

## Project Overview

A command-line assembler written in Rust for the 16-bit Hack computer
architecture, developed as part of the Nand2Tetris project.

The assembler translates symbolic Hack assembly (.asm) into binary
machine-code instructions (.hack), implementing instruction parsing,
symbol resolution, variable allocation, and machine-code generation.

The implementation uses buffered file I/O, hash maps, bitwise operations,
and pattern matching to translate assembly instructions into their
corresponding 16-bit binary representations.

The project is implemented entirely using the Rust standard library,
without external dependencies.

## Key Features

- 16-bit Hack machine-code generation
- A-instruction and C-instruction translation
- Symbol table construction using HashMap
- Label resolution and forward references
- Automatic variable allocation beginning at RAM address 16
- Predefined register and memory-mapped I/O symbols
- Bitwise address encoding
- Multi-pass assembly pipeline
- Buffered file I/O
- Command-line interface
- No external dependencies

## Project Architecture

The assembler is divided into three primary modules:

| Module | Responsibility |
| ------ | -------------- |
| `main.rs` | Application entry point, command-line arguments, assembly coordination, and file output |
| `parse.rs` | Instruction parsing, classification, symbol table generation, and symbol resolution |
| `code.rs` | Translation of assembly mnemonics and numeric addresses into binary representations |

## Assembly Pipeline

The assembler performs three passes over the input assembly file.

### Pass 1: Label Resolution

The assembler identifies label declarations and associates each label
with its corresponding instruction address in ROM.

Label declarations, blank lines, and full-line comments do not occupy
instruction addresses.

### Pass 2: Variable Allocation

The assembler identifies symbolic A-instructions that have not already
been defined in the symbol table.

New variables are assigned sequential RAM addresses beginning at
address 16.

The symbol table also contains predefined symbols, including R0-R15,
SP, LCL, ARG, THIS, THAT, SCREEN, and KBD.

### Pass 3: Machine-Code Generation

The assembler resolves symbolic addresses and translates each
A-instruction and C-instruction into its corresponding 16-bit
machine-code representation.

The resulting instructions are written to a .hack file.

```mermaid
flowchart TD
    A["Assembly Source (.asm)"] --> B["Pass 1: Label Resolution"]
    B --> C["Pass 2: Variable Allocation"]
    C --> D["Pass 3: Machine-Code Generation"]

    B --> S["Symbol Table (HashMap)"]
    C --> S
    S --> D

    D --> E["Machine Code (.hack)"]
```

## Instruction Encoding

The Hack architecture defines two primary machine instruction formats.

### A-Instructions

A-instructions load a 15-bit constant or address into the A register.

```text
0vvvvvvvvvvvvvvv
```

Examples:

```asm
@21
@R0
@variable
```

Numeric values are converted into binary using bitwise masking and
right-shift operations. Symbolic values are first resolved through
the symbol table.

### C-Instructions

C-instructions specify an ALU computation, destination registers,
and jump conditions.

```text
111accccccdddjjj
```

| Field | Size | Purpose |
| ----- | ---- | ------- |
| Opcode | 3 bits | Identifies a C-instruction |
| Computation | 7 bits | Specifies the ALU operation |
| Destination | 3 bits | Specifies destination registers |
| Jump | 3 bits | Specifies the jump condition |

The code generation module translates these fields independently
and combines them into a 16-bit machine instruction.

## Building and Running

### Prerequisites

- Rust
- Cargo
- A toolchain supporting the Rust 2024 edition

### Build

From the repository root:

```bash
cargo build
```

To build an optimized executable:

```bash
cargo build --release
```

### Usage

Pass an assembly file as a command-line argument:

```bash
cargo run -- testing/asmtemp.asm
```

The assembler generates a corresponding .hack file in the same
directory as the input file.

## Example

The following Hack assembly program computes 2 + 3 and stores the
result in RAM[0].

### Assembly Input

```asm
@2
D=A
@3
D=D+A
@0
M=D
```

### Machine-Code Output

```text
0000000000000010
1110110000010000
0000000000000011
1110000010010000
0000000000000000
1110001100001000
```

## Technical Concepts

This project explores several fundamental concepts in computer
architecture and systems programming:

- Instruction set architectures (ISA)
- Assembly language translation
- Symbol tables and address resolution
- Machine instruction encoding
- Memory-mapped I/O
- Buffered file processing
- Bitwise manipulation
- Multi-pass language processing

## Future Improvements

- Improved syntax validation and error reporting
- Support for inline comments
- Improved parsing of combined destination and jump instructions
- Comprehensive automated testing
- Integer-based instruction encoding
- Consolidation into a two-pass assembly pipeline

## Acknowledgments

The Hack computer architecture and assembler specification are
part of the [Nand2Tetris](https://www.nand2tetris.org/) project by
Noam Nisan and Shimon Schocken, authors of The Elements of
Computing Systems.

