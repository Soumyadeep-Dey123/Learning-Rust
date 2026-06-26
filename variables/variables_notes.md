## Constants

- Constants can have values or expressions assigned to it 
- What constants cant have is value of another variable assigned to it, bcz its very unpredictable
- Variables get their values assigned during run time, and this unpredictability cannot be implemented to constants
- Constants can have direct values like `180` or even expressions like `60 * 3` assigned to them, and in the later case, it gets calculated during run time 
- But, the value of one constant can be assinged to another constant
- Silly, but constants should always be in caps

## Data types
### Scalar types

- Integer can be of signed (ie, i8, i16 and so on) or of unsigned (ie, u8, u16 and so on) types
- `isize` or `usize` is basically dependant on the architecture, means a 64 bit system will assign 64 bits to the variable
- In case of any operation where the size is important, its important to explicitely mention the size of that variable
- Unsigned variables cannot be used to store signed Integer values
- Each signed variant can store numbers from -(2^n-1) to 2^n-1 -1. for eg, i8 can store numbers in the range of -2^7 to 2^7 -1, ie, -128 to 127
- Whereas unsigned vars can store numbers from 0 to 2^n -1. for eg, u8 can store numbers in the range of 0 to 255
- Values can also have a suffix attached to it(more about this in the main.rs file)
- Underscores in a value are visual seperator which makes numbers easier to read. Gets ignored by the compiler
- Numbers can be represented in decimal, hexadecimal(0xff), octal(0o723), binary(0b1010), and even in bytes(b'A')
- Rust also has floating point numbers, primarily f32 and f64. They are all signed
- Rust also has char, &str(string) and boolean values 

### Compound Types

- Compound types are like grouped values. Rust has 2 : Tuples and Arrays
- Tuples are like grouping different types of values into one fixed length data structure. Empty tuples are called units
- Arrays are like, what we have in most other language


