fn main() {
    // Collection Types:
    // Vectors - UTF8 - Hashmaps

    let _v: Vec<i32> = Vec::new();
    let _the_vec: Vec<i32> = vec![1, 2, 3];

    let mut _numbers: Vec<i32> = Vec::new();
    _numbers.push(5);

    println!("{:?}", _numbers);

    println!("{ }", &_the_vec[1]);

    let third = &_the_vec.get(2);

    match third {
        Some(item) => println!("{ }", item),
        None => println!("There is no third elements"),
    }
}
