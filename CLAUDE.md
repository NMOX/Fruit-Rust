# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Development Commands

### Building and Running
- `cargo build` - Compile the project
- `cargo run` - Run the main demonstration program
- `cargo check` - Fast syntax and type checking
- `cargo test` - Run tests (if any exist)
- `cargo clippy` - Run Rust linter for code quality
- `cargo fmt` - Format code according to Rust style guidelines

### Project Structure
This is an educational Rust project demonstrating Object-Oriented Programming concepts in Rust through a fruit-themed example.

## Architecture Overview

### Core Design Pattern
The project demonstrates how Rust achieves OOP principles without traditional inheritance:

**Four Main Modules:**
- `encapsulation.rs` - Data hiding with private fields and public methods (Apple, Orange structs)
- `inheritance.rs` - Trait-based inheritance with `Fruit` and `Citrus` traits
- `polymorphism.rs` - Generic functions and trait objects (FruitBasket, Grape)
- `abstraction.rs` - Interface abstraction via `Storage` and `FruitStorage` traits

### Key Architectural Patterns

**Trait Hierarchy:**
- `Fruit` trait: Base interface with `get_name()`, `get_color()`, `is_sweet()`
- `Citrus` trait: Extends Fruit with `get_acidity()`, `has_vitamin_c()`
- `Storage` and `FruitStorage` traits: Generic container abstractions

**Polymorphic Design:**
- `FruitBasket` uses `Vec<Box<dyn Fruit>>` for dynamic dispatch
- Generic functions like `describe_fruit<T: Fruit>()` for compile-time polymorphism
- Associated types in `FruitStorage` trait for type-safe containers

**Encapsulation Patterns:**
- Private struct fields with controlled public methods
- State validation in constructors and mutating methods
- Error handling with `Result<T, E>` for operations that can fail

### Main Entry Point
`main.rs` orchestrates demonstrations of all four OOP concepts through dedicated demo functions that showcase practical usage of each module's types and traits.