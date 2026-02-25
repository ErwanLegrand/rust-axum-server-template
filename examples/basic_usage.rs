//! Copyright (c) 2025 Erwan Patrick Legrand
//!
//! Basic usage example for a library generated from rust-base-template
//!
//! This example demonstrates the core functionality provided by the template.

fn main() {
    println!("Hello from rust-base-template!");

    // Example of error handling
    let result = do_something();
    println!("Result: {result}");
}

/// Example function that might return a string
fn do_something() -> String {
    // Simulate some work
    "Template working correctly!".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_do_something() {
        let result = do_something();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "Template working correctly!");
    }
}
