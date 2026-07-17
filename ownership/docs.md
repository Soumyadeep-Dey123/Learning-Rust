## Ownership

- When any var with a value of known size is created, it gets stored in the stack, and when the size of the value is not known, a pointer from the heap is assigned to that var and then that var is stored in the stack.
- The var is restricted to its scope. The moment its scope is over, the value is freed from its ownership, and freed from the memory too as a result. A variable is the owner of a value.
- In rust, string holds 3 properties : pointer, length and capacity. When a var is initialised using the `String` struct, the var holds the pointer's value in it
- If two vars are pointing to the same heap, as soon as it goes out of scope, the compiler tries to free space for both of them at the same time, which leads to the same heap getting cleared twice. And that is why, [in this picture](./trpl04-02.svg) the two vars cannot point to the same heap address

## References and borrowing

- After understanding how ownership works, sometimes its best to pass in the reference instead of passing the value and transfering the ownership itself. And in rust language, its called borrowing.
- Only one mutable reference can be used for a given var/value. Multiple mutable references will result in error. Once a mutable reference is made for a var, another reference cannot be created for the same. But one can be made in a scope and another outside of it, in the same function

### Why?

```rust
fn main(){
    let mut s = String::from("Hello"); //The value of s is mutable

    let r1 = &mut s; //A mutable reference of s is created, which lets the value to be changed
    let r2 = calculate_len(&s); //Another reference of s is passed and the result is stored in r2, which is '5'(the length of s)

    s.push_str("Hey There"); //But then the value of s is mutated, thus the value of r2 is not true to itself

    println!("{}, {}",r1,r2);
}

fn calculate_len(s: &String) -> usize{
    s.len()
}
```

And exactly bcz of this reason, only one mutable reference of the var can be made, and after that, no other reference can be made or passed down, the rust compiler will throw and error

---

> The benefit of having this restriction is that Rust can prevent data races at compile time. A data race is similar to a race condition and happens when these three behaviors occur:
>
> - Two or more pointers access the same data at the same time.
> - At least one of the pointers is being used to write to the data.
> - There’s no mechanism being used to synchronize access to the data.
