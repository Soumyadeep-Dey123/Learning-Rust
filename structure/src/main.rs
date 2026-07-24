#[derive(Debug)]

// struct User {
//     active: bool,
//     username: String,
//     email: String,
//     sign_in_count: u64,
// }

struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    //everything within this implementation will be associated with Rectangle
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    // let mut user1 = User {
    //     active: true,
    //     username: String::from("someusername123"),
    //     email: String::from("someone@example.com"),
    //     sign_in_count: 1,
    // };
    //
    // user1.email = String::from("anotheremail@example.com");
    //
    // let user2 = User {
    //     email: String::from("another@example.com"),
    //     ..user1 //user1 becomes unusable after this
    // };
    //
    //
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };
    let sq = Rectangle::square(3);
    // println!(
    //     "The area of the rectangle is {} square pixels.",
    //     area(&rect1)
    // );
    // println!("rect1 is {rect1:?}");
    // dbg!(&rect1);
    //
    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));
    println!("Area of square is {}", sq.area());
}

// fn build_user(email: String, username: String) -> User {
//     User {
//         active: true,
//         username,
//         email,
//         sign_in_count: 1,
//     }
// }
