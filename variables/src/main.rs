fn main() {
//    let fn = 1;
    let mut age = 32;
    println!("Value of age is {age}");
    
    age = 25;
    println!("Second value of age is {age}");

    const PI: f32 = 3.14;
    println!("PI value is {PI}");

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3; 
    //const THREE_HOURS_IN_SECONDS: u32 = 60 + age; will give an error cz the value is being derived
    //from a variable, which can be very uncertain - just rust things
    
    println!("Value of three hours in seconds is {THREE_HOURS_IN_SECONDS}");

    let apples = 32;
    println!("1st : There are {apples} apples");

    let apples = 10;
    println!("2nd : There are {apples} apples");

    let x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");

    let a = 234u8;

    println!("Value of a is {a}"); //Will print 234, cz u8 will be interpreted as the datatype 
    
    let s = 10_000; //Numbers can also be typed like this, for the dev to understand better
    
    println!("Value of s is {s}"); //Will print 10000

    let numb: u8 = random_number() + 56; 

    println!("Value of the returned number is {numb}"); //will crash in debug mode, but returns 0 in
                                                        //release mode.

    // for u8, values after 255, will be treated as :
    // 256 -> 0
    // 257 -> 1, and so on 
    
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (_x, y, _z) = tup;

    let third_value = tup.2;

    println!("The value of y is: {y}");
    println!("Third value in the tuple is {third_value}");

    
}

fn random_number() -> u8 {
    200
}
