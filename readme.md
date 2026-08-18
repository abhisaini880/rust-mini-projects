## This is a series of projects written in Rust language. The idea is to learn Rust via building.

### Projects
1. Command-Line Calculator
Concepts Covered: Basic syntax, variables, functions, control flow (if, match), I/O

What You’ll Build: A simple calculator that reads two numbers and an operator (+, -, *, /) from the command line and prints the result.

This project introduces you to Rust’s basics: reading user input, working with different data types, and using match expressions for control flow. You’ll quickly encounter Rust’s strict type system and learn how to handle parsing errors gracefully.

Stretch Goal: Add support for parentheses or additional operations like exponentiation and modulo.

2. Guessing Game
Concepts Covered: Random number generation, loops (loop, while), user input, type conversion

What You’ll Build: A classic guessing game where the program generates a random number between 1–100, and the user keeps guessing until they get it right.

This project appears in The Rust Book for good reason — it’s perfect for understanding loops, the Result type, and how to work with external crates (you’ll add rand to your Cargo.toml). You’ll also get comfortable with error handling patterns.

Bonus: Track and display the number of attempts it takes to win.

3. To-Do List CLI
Concepts Covered: Vectors, strings, enums, basic file I/O (std::fs)

What You’ll Build: A command-line application that lets users add tasks, list all tasks, and mark them as complete. Tasks persist between sessions using a simple text file.

This introduces you to Rust’s owned types (String vs &str), working with collections, and basic file operations. You’ll define your first custom types and learn how data ownership works when passing values between functions.

Tip: Start with an in-memory implementation, then add file persistence.

4. Text-Based Adventure Game
Concepts Covered: Structs, methods, enums, pattern matching

What You’ll Build: A simple adventure game where players navigate rooms, collect items, and interact with their environment through text commands like “go north” or “take key.”

This project is where Rust’s enums really shine. You’ll model game states, implement methods on structs, and use pattern matching extensively. It’s also a great opportunity to practice organizing code across multiple modules.

Stretch Goal: Add an inventory system and implement win/lose conditions.

5. Temperature Converter
Concepts Covered: Enums, match, functions, user input

What You’ll Build: A converter that handles Celsius, Fahrenheit, and Kelvin conversions based on input like “32 F to C.”

enum TemperatureUnit {
    Celsius,
    Fahrenheit,
    Kelvin,
}
This seemingly simple project teaches you how to use enums to represent state and how to parse and validate user input effectively. You’ll write conversion logic that handles all possible unit combinations.

6. Simple HTTP Server (Using std::net)
Concepts Covered: Networking basics, Result handling, string parsing

What You’ll Build: A minimal HTTP server using only the standard library that responds with “Hello, World!” to any GET request.

Write on Medium
Working with TcpListener and TcpStream gives you hands-on experience with Rust’s approach to systems programming. You’ll handle multiple connections, parse basic HTTP requests, and construct responses — all without external frameworks.

Note: The goal here is understanding fundamentals, not building a production server.

7. CSV Parser
Concepts Covered: File I/O, string manipulation, error handling with Result, vectors of structs

What You’ll Build: A parser that reads CSV files (like name,age\nAlice,30\nBob,25) and converts them into structured data you can query and filter.

This project forces you to think about error handling at every step. What happens if the file doesn’t exist? What if a row has the wrong number of columns? You’ll create custom error types and use Result chains extensively.

Bonus Challenge: Handle quoted fields and commas within quoted strings.

8. Mini Blog Engine (In-Memory)
Concepts Covered: Structs, HashMap, ownership/borrowing, lifetimes (basic), methods

What You’ll Build: An in-memory blog system supporting CRUD operations (Create, Read, Update, Delete) on posts. Each post has a title, body, and timestamp.

This is where Rust’s ownership model becomes critical. You’ll store posts in a HashMap, pass references around, and potentially encounter your first lifetime annotations. It’s challenging but incredibly instructive.

Stretch Goal: Add tags and implement keyword search functionality.

9. Unit Converter (With Traits)
Concepts Covered: Traits, generics, associated types

What You’ll Build: A flexible conversion system that works with different unit types (length, weight, temperature) through a shared trait.

trait Convertable {
    fn to_base(&self) -> f64;
    fn from_base(base: f64) -> Self;
}
Traits are Rust’s approach to abstraction and polymorphism. This project teaches you how to define behavior that multiple types can implement, laying the groundwork for understanding Rust’s powerful type system.

10. Concurrent Web Scraper
Concepts Covered: Concurrency, threads or async/await, error handling, external crates (reqwest, tokio)

What You’ll Build: A scraper that fetches multiple web pages concurrently and extracts information like titles or status codes.

This capstone project introduces you to Rust’s concurrency story. Start with std::thread to understand the basics, then graduate to async/await with tokio. You’ll see how Rust’s ownership rules prevent data races at compile time — a huge advantage over other languages.

Note: This project requires adding dependencies to Cargo.toml and reading external documentation.
