# 🎮 Rust - Guessing Game 🎯

## 💡 What is this?

🎲 **Rust - Guessing Game** is a terminal-based thriller where your job is simple:  
Guess the **secret number** between 1 and 100.  
But beware — the machine doesn't go easy on anyone. 😈

> *Can you win the mind game?*

### 📚 **Educational Focus**
This project now features **comprehensive comments and documentation** making it perfect for:
- 🎓 **Learning Rust fundamentals**
- 🔍 **Understanding error handling patterns**
- 📖 **Exploring Rust-specific concepts** like variable shadowing, match expressions, and ownership
- 🛠️ **Best practices** in code organization and readability

---

## 🧠 Gameplay Demo

```
🎯 Welcome to the Ultimate Number Guessing Challenge!
I've secretly picked a number between 1 and 100.
Think you can guess it? Let the game begin!

🔢 Enter your guess:
17
🎲 You guessed: 17
📉 Too low! Aim higher.
–––––––––––––––––––––––––––––––––
🔢 Enter your guess:
77
🎲 You guessed: 77
📈 Too high! Try a smaller number.
–––––––––––––––––––––––––––––––––
🔢 Enter your guess:
42
🎲 You guessed: 42
🎉 Bingo! You nailed it!
🎊 The secret number was indeed 42. Well played!
🚀 Thanks for playing. Until next time, champion!
```

---

<p align="center">
  <img src="https://media.giphy.com/media/j5QcmXoFWl7iM/giphy.gif" width="300" alt="winning gif" />
</p>

---

## 🛠 Tech Stack

| Language | Crates Used | Platform |
|----------|-------------|----------|
| 🦀 Rust | [`rand`](https://crates.io/crates/rand) | 🖥️ Terminal CLI |

---

## 🚀 Getting Started

> **Clone → Run → Win**

```bash
# Step 1: Clone the repo
git clone https://github.com/Mahas1234/guessing_game.git

# Step 2: Move into the directory
cd guessing_game

# Step 3: Run the game
cargo run
```

---

## ✨ Features

- **⚙️ Command-line game loop**
- **🔁 Replay as many times as you want**
- **❌ Handles non-number input gracefully**
- **🎉 Win screen with celebration**
- **🎲 Powered by true randomness (rand crate)**
- **📚 Heavily commented for educational purposes**

## 🎓 Code Quality and Learning

The codebase has been updated with a strong focus on readability and learning:

- **📖 Comprehensive Comments**: Every section, from imports to game logic, is thoroughly explained to help you understand the *why* behind the code.
- **📦 Clear Variable Naming**: Variables are named to be self-explanatory (e.g., `user_input`, `secret_number`).
- **🛠️ Rust Pattern Explanations**: Includes explanations of key Rust concepts like **variable shadowing** and the **match** control flow operator.
- **🧼 Clean Formatting**: The code is well-formatted and organized into logical sections for easy reading.
- **🚨 User-Friendly Error Messages**: Clear, helpful error messages guide the user when they enter invalid input.

---

## 🌈 Roadmap Ideas

| Feature | Status |
|---------|--------|
| 🎚 Difficulty Levels | ⬜ Not yet |
| ⏱️ Timer Mode | ⬜ Not yet |
| 📊 Scoreboard | ⬜ Not yet |
| 🌐 WebAssembly UI | ⬜ Not yet |
| 🤖 AI that taunts you | ⬜ Coming soon? |
| 📝 Code Documentation | ✅ **Completed!** |
| 🛡️ Input Validation | ✅ **Enhanced!** |

---

## 📁 Project Structure

```
guessing_game/
├── src/
│   └── main.rs        # Main game logic (now with comprehensive comments!)
├── Cargo.toml         # Dependencies & metadata
├── Cargo.lock         # Dependency lock file
└── README.md          # This beautiful file
```

---

## 📚 What You'll Learn

By studying this codebase, you'll understand:

- **🦀 Rust Basics**: Variables, mutability, and data types
- **🔄 Control Flow**: `loop`, `match`, and conditional statements
- **⚠️ Error Handling**: Using `Result<T, E>` and `expect()` methods
- **📥 User Input**: Reading from stdin and parsing strings
- **🎲 External Crates**: Using the `rand` crate for random number generation
- **🔧 Pattern Matching**: Leveraging Rust's powerful `match` expressions
- **👥 Variable Shadowing**: A unique Rust feature for variable reuse

---

## 👨‍💻 Author

Crafted with ❤️ and a sprinkle of RNG by **Mahaswi**  
*Enhanced with comprehensive documentation for the Rust learning community!*
