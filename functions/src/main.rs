fn main() {
    //there is notion of hoisting as in JS;
    // also parameters
    another_function();
    // parameter type is required
    function_with_parameters(32, '🏃');

    // Statements and Expressions

    // Statements are instructions that perform some action and do not return a value
    // Expressions evaluate to a resultant value

    let _y = 6; // Statement
    let y = {
        // Expression
        let x = 3;
        x + 1
    };
    println!("Value of y is {y}");

    // Functions with Return Values
    fn five() -> i32 {
        // no semicolon means this is a return value
        2
    }

    let val = five();
    println!("{val}");
}

fn another_function() {
    println!("Hi from another_function");
}

fn function_with_parameters(num: i32, ch: char) {
    println!("Hi from function_with_parameters, {num}, {ch}");
}
