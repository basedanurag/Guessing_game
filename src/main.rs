// ================================
// IMPORTS AND DEPENDENCIES
// ================================

// Import the Ordering enum from std::cmp for comparing values
// This provides Less, Greater, and Equal variants for comparison results
use std::cmp::Ordering;

// Import the io module from the standard library
// This gives us access to input/output functionality, specifically stdin for user input
use std::io;

// Import random number generation functionality from the rand crate
// - rng: provides access to the default random number generator
// - Rng: trait that defines methods for generating random numbers
use rand::{rng, Rng};

// ================================
// GAME CONFIGURATION CONSTANTS
// ================================

// Define the valid range for guessing game
// Using constants makes the code more maintainable and reduces magic numbers
const MIN_NUMBER: u32 = 1;
const MAX_NUMBER: u32 = 100;

// ================================
// MAIN GAME FUNCTION
// ================================

fn main() {
    // ================================
    // GAME INITIALIZATION
    // ================================
    
    // Display welcome message and game instructions to the user
    // Using println! macro for formatted output with emojis for better UX
    println!("🎯 Welcome to the Ultimate Number Guessing Challenge!");
    println!("I've secretly picked a number between {MIN_NUMBER} and {MAX_NUMBER}.");
    println!("Think you can guess it? Let the game begin!\n");

    // Generate the secret number that the player needs to guess
    // - rng() creates a random number generator instance
    // - random_range(MIN_NUMBER..=MAX_NUMBER) generates a number within our defined range
    // - The variable is immutable (let, not let mut) since we don't change it
    let secret_number = rng().random_range(MIN_NUMBER..=MAX_NUMBER);

    // ================================
    // MAIN GAME LOOP
    // ================================
    
    // Start an infinite loop that continues until the player guesses correctly
    // This is the core game loop that handles: input -> validation -> comparison -> feedback
    loop {
        // ================================
        // USER INPUT SECTION
        // ================================
        
        // Prompt the user to enter their guess
        println!("🔢 Enter your guess:");

        // Create a mutable String to store the user's raw input
        // Must be mutable (mut) because we'll modify it when reading input
        // String::new() creates an empty, growable string
        let mut user_input = String::new();

        // Read user input from standard input (stdin)
        // This is a method chain that:
        // 1. Gets stdin handle with io::stdin()
        // 2. Reads a line into our user_input string with read_line(&mut user_input)
        // 3. Handles potential I/O errors with expect()
        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read your input. Please try again.");

        // ================================
        // INPUT VALIDATION AND PARSING
        // ================================
        
        // Convert the string input to a number with error handling
        // RUST PATTERN EXPLANATION: Variable Shadowing
        // We're creating a new variable with the same name 'guess_number' but different type
        // - First 'user_input' is a String containing raw text from user
        // - Second 'guess_number' will be a u32 (number) after successful parsing
        // This is called "shadowing" in Rust - reusing variable names with different types
        // It's preferred over having variables like guess_str and guess_num
        let guess_number: u32 = match user_input.trim().parse() {
            // If parsing succeeds, extract the number and assign it to guess_number
            Ok(num) => {
                // Validate that the number is within the valid game range
                if num < MIN_NUMBER || num > MAX_NUMBER {
                    println!("⚠️  Please enter a number between {MIN_NUMBER} and {MAX_NUMBER}. You entered: {num}");
                    continue;
                }
                num
            },
            // If parsing fails (invalid input), handle the error gracefully
            Err(_) => {
                println!("⚠️  That doesn't look like a valid number. Please enter a number between {MIN_NUMBER} and {MAX_NUMBER}.");
                println!("    Examples: 42, 7, 99");
                // Continue to next loop iteration, asking for input again
                // This prevents the program from crashing on invalid input
                continue;
            }
        };

        // Display the parsed guess back to the user for confirmation
        println!("🎲 You guessed: {guess_number}");

        // ================================
        // COMPARISON LOGIC
        // ================================
        
        // Compare the user's guess with the secret number
        // This uses Rust's match expression with the Ordering enum
        // - guess_number.cmp(&secret_number) returns an Ordering variant
        // - match allows us to handle each possible comparison result
        match guess_number.cmp(&secret_number) {
            // If guess is less than secret_number
            Ordering::Less => println!("📉 Too low! Aim higher."),
            // If guess is greater than secret_number
            Ordering::Greater => println!("📈 Too high! Try a smaller number."),
            // If guess equals secret_number - WINNING CONDITION!
            Ordering::Equal => {
                println!("🎉 Bingo! You nailed it!");
                println!("🎊 The secret number was indeed {secret_number}. Well played!");
                // Break out of the infinite loop, ending the game
                break;
            }
        }

        // Add a visual separator between guess attempts for better readability
        println!("–––––––––––––––––––––––––––––––––");
    }
    // End of main game loop

    // ================================
    // GAME CONCLUSION
    // ================================
    
    // Display farewell message after the player wins and exits the loop
    println!("🚀 Thanks for playing. Until next time, champion!");
}
