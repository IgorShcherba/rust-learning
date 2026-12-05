fn main() {
    // if Expressions
    let number = 5;
    // condition MUST be a bool
    if number <= 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    // result of if expression can be assigned to a variable
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("number is: {number}");

    // if and else arms should return same type, below code won't compile
    // let result = if condition { 4 } else { "string" };

    // Loop while and for

    // Loop, infinite loop
    // loop {
    //     println!("again");
    // }

    // Returning values from loops
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("the result is: {result}");

    // You can specify a loop label, starts w single quote

    // let mut count = 0;
    // 'counting_up: loop {
    //     println!("count = {count}");
    //     let mut remaining = 10;

    //     loop {
    //         println!("remaining = {remaining}");
    //         if remaining == 9 {
    //             break;
    //         }
    //         if remaining == 2 {
    //             break 'counting_up;
    //         }
    //         remaining -= 1;
    //     }

    //     count += 1;
    // }

    // while

    // let mut number = 3;

    // while number != 0 {
    //     println!("{number}!");

    //     number -= 1;
    // }

    // println!("Liftoff!!!");

    // for

    // let a = [10, 20, 30, 40, 50];
    // let mut index = 0;

    // while index < 5 {
    //     println!("the value is: {}", a[index]);

    //     index += 1;
    // }

    // let a = [10, 20, 30, 40, 50];

    // for item in a {
    //     println!("the value is: {item}");
    // }

    for number in (1..=4).rev() {
        println!("number is: {number}");
    }
}
