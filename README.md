# Fruit-Rust: OOP Concepts in Rust
A comprehensive educational project demonstrating how Object-Oriented Programming principles are expressed in Rust.

## Overview

This project shows how Rust handles the four main OOP concepts:
- **Encapsulation**: Using structs and `impl` blocks with public/private fields and methods
- **Inheritance**: Using traits and composition instead of classical inheritance
- **Polymorphism**: Using generics, trait objects, and trait bounds
- **Abstraction**: Using traits to define interfaces and hide implementation details

## Running the Examples

```bash
cargo run
```

## Project Structure

- `src/encapsulation.rs` - Demonstrates data hiding and controlled access
- `src/inheritance.rs` - Shows trait-based inheritance patterns
- `src/polymorphism.rs` - Examples of generic and dynamic polymorphism
- `src/abstraction.rs` - Interface abstraction through traits

## Key Rust OOP Concepts Demonstrated

### Encapsulation
- Private fields with public methods
- Controlled state mutation
- Data validation in constructors

### Inheritance (Rust Style)
- Trait definitions as contracts
- Default trait implementations
- Trait composition and bounds

### Polymorphism
- Generic functions with trait bounds
- Trait objects for dynamic dispatch
- Multiple trait implementations

### Abstraction
- Associated types in traits
- Generic trait implementations
- Interface-based programming
