# 🎯 Guessing Game (Rust)

A simple CLI-based number guessing game

---

## ⚙️ How it works

1. The program generates a random number from **1 to 100**
2. It continuously asks the user for input
3. Input is:

   * Trimmed (`trim()`)
   * Parsed into an integer (`parse()`)
4. Rust’s `match` is used to handle:

   * `Ok(number)` → valid input
   * `Err(_)` → invalid input (shows error message)
5. The program compares the guess:

   * Greater → "Too high"
   * Smaller → "Too low"
   * Equal → You win 


---
## Key Concept Learned

```rust
let input: i32 = match input.trim().parse() {
    Ok(num) => num,
    Err(_) => {
        println!("Please enter a valid number");
        return;
    }
};
```