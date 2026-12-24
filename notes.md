
# DAY 01 - RUST FUNDAMENTALS NOTES

## 1. Introduction to Rust

Rust is a modern systems programming language
designed for performance, reliability and memory safety.

It is useful for:

- Systems programming
- Embedded systems
- Operating system development
- Command-line applications
- Backend development
- Performance-critical applications

### Important Features

1. Memory safety
2. High performance
3. Ownership system
4. Borrowing
5. Concurrency support
6. Strong type system

---

## 2. Programming Language Fundamentals

A programming language allows humans
to provide instructions to computers.

### Types of Programming Languages

A. Machine Language
- Uses binary digits (0 and 1).
- Directly understood by the processor.
- Difficult for humans to write.

B. Assembly Language
- Uses symbolic instructions.
- Requires an assembler.
- Closely related to processor architecture.

C. High-Level Language
- Easier for humans to understand.
- Provides abstractions.
- Examples: Rust, C, C++, Python.

---

## 3. Compiler vs Interpreter

### Compiler

A compiler translates source code into
another form, commonly machine code,
before the program executes.

### Interpreter

An interpreter executes program instructions
through an execution environment.

### Differences

| Compiler | Interpreter |
|---|---|
| Translates code before execution | Executes through an interpreter |
| Can produce an executable | Commonly executes instructions directly |
| Rust uses compilation | Python commonly uses an interpreter |

---

## 4. Rust Architecture

Important components of the Rust ecosystem:

### rustup
Manages Rust toolchains and installations.

### rustc
The Rust compiler.

### Cargo
Rust's package manager and build tool.

### MIR
Mid-level Intermediate Representation.
It is used internally during compilation.

### LLVM
A compiler infrastructure used by Rust
to generate optimized machine code.

---

## 5. Rust Compilation Process

Basic compilation flow:

Rust Source Code (.rs)
        |
        v
Rust Compiler (rustc)
        |
        v
Compiler Intermediate Representations
        |
        v
LLVM Backend
        |
        v
Machine Code
        |
        v
Executable Program

Note:
This is a simplified view of compilation.
Rust compilation includes several analysis
and transformation stages.

---

## 6. Borrow Checker Introduction

The borrow checker is a Rust compiler component
that checks ownership and borrowing rules.

Its purpose is to prevent invalid memory access
and enforce safe use of references.

Important related terms:

- Ownership
- Borrowing
- References
- Lifetimes

These topics will be studied in greater depth
in later lessons.

---

## 7. First Rust Program

Example:

fn main() {
    println!("Hello, Rust!");
}

Explanation:

- fn defines a function.
- main is the program's entry point.
- println! is a macro.
- Text inside quotation marks is a string literal.
- Semicolon ends the statement.

---

## 8. Important Rust Terms



| Rust -- Systems programming language |
| rustc -- Rust compiler |
| Cargo -- Project and package manager |
| rustup -- Toolchain manager |
| MIR  -- Intermediate representation |
| LLVM -- Compiler infrastructure |
| Macro -- Code-generating construct |
| Borrow Checker --- Checks ownership and borrowing rules |

---

## 9. Day 1 Learning Summary

Rust is a compiled systems programming language.
It uses a compiler toolchain to transform source
code into executable machine code.

Cargo helps manage Rust projects.
The borrow checker enforces important memory
safety rules during compilation.
