#![allow(unused)]
fn main() {
    let mut s = "Hello world"; // This is stored in the stack
    {
        let x = "Hello from X"; //X cannot be accesed out of this scope(within '{}')
    } //as the scope ends, a drop function is called upon 'x' to free it from the memory

    let mut st = String::from("hello"); //This is stored in heap, is growable

    // s.push_str(" Original"); // no method named `push_str` found for reference `&str` in the current scope
    st.push_str(" WOrld");

    println!("st = {st}");

    let mut x = 5;
    let y = x; //copy; x and y arent related

    x = 10;
    println!("X is {x}; Y is {y}");

    let x_string = String::from("I am X");
    // let y_string = x_string; // this makes x_string invalid, cz two vars cannot point to the same
    // heap. Check docs for more
    let y_string = x_string.clone(); // This creates a new heap address and clones all the
    // properties of x_string into y_string. By default rust doesnt copy values from heap, cz its
    // very computationally expensive

    println!("X_string is {x_string}");
    println!("Y_string is {y_string}");

    let num = 10;
    let result = add(10);

    let mut name = String::from("Soumyadeep Dey");
    let s = gives_ownership();
    let s2 = takes_and_gives_back(s);
    // takes_ownership(name); //Moves value from the scope of main to the scope of takes_ownership,
    //thus when the scope of takes_ownership ends, the value is already
    //cleared from the heap, cz its scope ends

    println!("Num is {num} and result = {result}");
    println!("Value of name is {name}");
    println!("S = {s2}");

    let l = calculate_length(&mut name);
    println!("The length of {name} is {l}");
}

fn takes_ownership(s: String) {
    println!("Inside Ownership {s}");
}

fn gives_ownership() -> String {
    //Gives ownership to the main function, if called inside of it
    let s = String::from("This is a string from gives_ownership");
    s
}

fn takes_and_gives_back(s: String) -> String {
    println!("S in takes_and_gives_back {s}");
    s
}

fn add(x: i32) -> i32 {
    x + 10
}

fn calculate_length(s: &mut String) -> usize {
    //Giving a mutable reference, so that if the value
    //needs to be mutated, it can be done without loosing
    //ownership
    let result = s.len();
    result
}
