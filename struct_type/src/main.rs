#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    struct User {
        active: bool,
        username: String,
        email: String,
        sign_in_count: u64,
    }

    let mut user = User {
        active: true,
        email: String::from("example@email.com"),
        username: String::from("username"),
        sign_in_count: 333,
    };

    println!("{}", user.email);

    user.email = String::from("newone@email.com");

    println!("{}", user.email);

    fn build_user(email: String, username: String, active: bool) -> User {
        User {
            email,
            username,
            active,
            sign_in_count: 3,
        }
    }

    let user2 = build_user(String::from("email3123"), String::from("username"), false);
    println!("{}", user2.email);

    // There is also tuple structs

    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);

    let black = Color(0, 0, 0);

    println!("{}", black.2);

    let width1 = 30;
    let height = 50;

    println!("Area of rectangle is {}", area(width1, height));

    println!("Area of rectangle is {}", area_tuples((20, 20)));

    let mut rectangle = Rectangle {
        width: 30,
        height: 2,
    };
    println!("{:#?}", rectangle);
    rectangle.height = 4;
    println!("Area of rect is {}", area_struct(&rectangle));
}

fn area(width: u32, height: u32) -> u32 {
    width * height
}

fn area_tuples(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}

fn area_struct(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
