fn main() {
    println!("Hello, world!");
    my_function(10);
    println!("Calling expressive_function");
    expressive_function();
    let z = is_even(5);
    println!("value of z is {z}");

    // Ternary operator in rust example
    let marks_scored = 85;
    let student_result = if marks_scored >= 60 { "Pass" } else { "Fail" };
    println!("Status: {student_result}"); // Outputs: Status: Pass
    //
    loop_till_10(4);

    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");

    println!("Running liftoff function");
    liftoff(); //while loop demonstration
    //
    println!("Running array_traversal");
    array_traversal(); // for loop demonstration
}

fn my_function(x: i32) {
    println!("Hello from my function {x}")
}

fn expressive_function() {
    let y = {
        let x = 3;
        x + 1 // Putting ';' will not return the value to y
        // Using 'return x+1;' will return the value
    };

    println!("The value of y is: {y}");
}

fn is_even(x: i32) -> bool {
    if x % 2 == 0 {
        return true;
    }
    println!("the number is not even");
    false
}

fn loop_till_10(n: i32) {
    let mut num = n;

    loop {
        //looping without conditions = infinite loop
        println!("Value of num is {num}");

        if num == 10 {
            break;
        }

        num = num + 1;
    }
    println!("this is the end");
}

fn liftoff() {
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}

fn array_traversal() {
    let arr = [1, 2, 3, 4];
    for element in arr {
        println!("the value is: {element}");
    }

    // Print 1 to 5
    println!("Printing 1 to 5 using for loop and range");
    for num in 1..=5 {
        println!("Looping : {num}");
    }
}
