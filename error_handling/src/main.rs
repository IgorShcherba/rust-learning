fn main() {
    // // Approach 1
    // enum Option<T> {
    //     // Define the generic Option type
    //     Some(T), // Represents value
    //     None,    // Represents no value
    // };

    // // Approach 2
    // enum Result<T, E> {
    //     // Define the generic Result type
    //     Ok(T),  // Reprersents Value
    //     Err(E), // Represents as error
    // }
    // Approach 1 example
    fn _divide_option(numerator: f64, denominator: f64) -> Option<f64> {
        if denominator == 0.0 {
            None
        } else {
            Some(numerator / denominator)
        }
    }
    // Approach 2 example
    fn divide(nominator: f64, denominator: f64) -> Result<f64, String> {
        if denominator == 0.0 {
            Err(String::from("can't divide by zero"))
        } else {
            Ok(nominator / denominator)
        }
    };

    let result = divide(10.0, 2.0);

    match result {
        Ok(x) => println!("Result: {}", x),
        Err(message) => println!("{ }", message),
    }
}
