# Active Spike — Learn Rust

> Started: 2026-01-30 | Resumed: 2026-05-15 | Paused : 2026-05-22 | Resumed : 2026-06-26 | Paused 2026-07-31 | Deadline: open
> Goal: Get comfortable with Rust fundamentals by following the Rust Book and Piyush Garg's tutorial — well enough to eventually build systems-level projects like a web server in Rust or Go.

## Progress

### Fundamentals

- [x] Variables, mutability, data types, functions
- [x] Ownership, borrowing, and the borrow checker
- [x] Slices and references
- [x] Structs and methods
- [ ] Enums and pattern matching (`match`, `if let`)
- [ ] Error handling (`Result`, `Option`, `?` operator)

### Intermediate

- [ ] Packages, crates, and modules
- [ ] Collections — `Vec`, `HashMap`, `String`
- [ ] Traits and generics
- [ ] Lifetimes
- [ ] Closures and iterators

### Projects

- [x] Hello World (standalone `rustc` + Cargo)
- [x] Guessing Game — Chapter 2
- [ ]
- [ ]

## Notes & Learnings

### Resources

- The Rust Book — https://doc.rust-lang.org/book/
- Piyush Garg's Rust tutorial - https://youtube.com/playlist?list=PLinedj3B30sA_M0oxCRgFzPzEMX3CSfT5&si=IPJ3ivNrPlOcAWBK

### Setup

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh

# Make sure gcc is installed, and restart terminal for env vars to take effect
rustc --version
```

### Terminologies

- **Crate** — collection of Rust source files; can be a library or a binary
- **Cargo** — package and project manager, like Composer or npm
- **Macro** — shortcut commands like `println!`, `vec!`; the `!` is the tell

> Chapter notes are kept inside each project directory — see `guessing_game/notes.md`

### Key concepts

<!-- Fill as you go -->

- By default, variables in rust are immutable.
- Variables are by default given a datatype when any value is assigned to them. But rust comes with a lot of data types. Constants on the other hand need to be typed by the developer himself. Constants cannot be declared as mutable. Constants should always have values and not variables assigned to it. More about this in [variables_notes](./variables/variables_notes.md#constants)
- Integers are typed in two ways, signed and unsigned. Signed integers are typed as `i8` all the way to `i128`, where the number is the number of bits assigned to the integer. For eg, a variable with `i32` type will be a signed integer with 32 bits of memory assinged to it. Unsigned integers are typed as `u8`, `u16` and so on. If the variable that one is assigning, needs to have a memory which is architecture dependant, then instead of assigning a constant size, one needs to assign `isize`
- Whenever multiple data types are possible for a given var, its better to explicitely mention the datatype of that var
- When a data is put on the heap, a certain amount of space is requested from it. The memory allocator finds an empty spot that is big enough, marks it as being in use, and returns the pointer of that location. This process is called allocating on the heap
- Keeping track of what parts of code are using what data on the heap, minimizing the amount of duplicate data on the heap, and cleaning up unused data on the heap so that you don’t run out of space are all problems that ownership addresses. Knowing that the main purpose of ownership is to manage heap data can help explain why it works the way it does.

### Things that tripped me up

<!-- Rust will fight you. Document it here. -->

- Shadowing, is a new concept in rust, which primarily is a way of reassigning value using the same variable name. Mutable values dont need `let` keyword to be used, but immutable variables need to reinitialised using `let`. Shadowing can help assign same variable name to a totally different value and type, and even help to add on previously stored value.
- In rust, the compiler often creates rules which you have to follow strictly. One of them is ownership which is valid only within a scope. You can pass references, but when passing a value, its owner changes as well.

## Outcome

> Fill this when closing the spike.
> Did it go to the vault, a project, or was it just learning?
