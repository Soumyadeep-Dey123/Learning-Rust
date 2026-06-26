- Quite like most languages, in rust only the main() gets executed
- Type should be declared of arguments in the function declaration
- Statements are instructions that perform some action and do not return a value. for eg, storing value in a var, declaring a function etc
- Expressions evaluate to a resultant value. For eg, calling a function, macro or doing 5+3

### Control Statements

- Only boolean values are accepted(ie, true or false). Truthy/Falsey values, like checking value of a variable, is not accepted
- Ternary operator in rust is a lil different. It uses if else in the same line. (Look at main function)
- Loops can be used to return values as well, especially `loop{}`
- Loops can be labelled as well.

```rust
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
```

- for loop in rust is kinda like foreach loop of php, and is best used to traverse arrays or data structures
