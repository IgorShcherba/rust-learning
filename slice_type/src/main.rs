fn main() {
    // let s = String::from("Hello world");

    // let hello = &s[0..5];
    // let world = &s[6..s.len()];
    // let hello_world = &s[..];
    // println!("{}", hello);
    // println!("{}", world);
    // println!("{}", hello_world);

    let s2 = String::from("hellloworld");

    let fw = first_word(&s2);

    println!("first word is: {}", fw);

    let mut a = [1, 2, 3];

    a[1] = 4;

    let aslice = &a[..];

    println!("{:?}", aslice);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        println!("{} {}", item, b' ');
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}
