# Decoding 2.1 :

```rust
use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
```

---

`use std::io;` -> importing standard io library (like c and c++). The io library comes from the standard library, known as std.

`fn main()` -> function decleration. Main function is the entry point of rust code. It is the only code block that will run (and other functions only if they are called within the main function).

`println!`(a macro, not a function) -> helps to display/output (like in other languages).

Syntax:

```rust
println!("Age: {}", age);
println!("{} + {} = {}", a, b, a+b);
```

> A macro is like a shortcut. `println!` turns into `std::io::_print` during compile time and then gets converted into machine code.

#### Storing Value

`let mut guess = String::new();` -> stores value

How?

`let apples = 5;` -> syntax to declare a variable with a value of 5.

```rust
let apples = 5; // immutable
let mut bananas = 5; // mutable
```

> `String::new`, a function that returns a new instance of a String. String is a string type provided by the standard library. In other words, `String::new()` means “Hey String type, please create a new empty string for me.”

`io::stdin().read_line(&mut guess)` -> takes input. `io::stdin()` calls in the stdin function from io library. The full job of read_line is to take whatever the user types into standard input and append that into a string (without overwriting its contents), so we therefore pass that string as an argument.`mut` conveys that the variable is of mutable.

A variable cannot be used to store user input value, unless its of a mutable variable

> The style of taking input is similar to C and C++.

`.expect("Failed to read line");` -> throws expection msg if user input fails

=======================================================================================

# Decoding 2.2

Goal : Generate a secret number that the user will try to guess.

First, adding a new dependancy in the project -> `rand` -> while will generate a random integer -> under dependancies in `Cargo.toml`

**Code:**

```rust
use rand::Rng;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100); //generates a random number from range of 1-100

    println!("Please input your guess.");

    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
    println!("The secret number is: {secret_number}");
}

```
