fn main() {
    // Reference is a non-owning pointer

    let s1 = String::from("Hello");
    let s2 = String::from("world");
    // & means we use references (or we 'borrow') - meaning there is no move happening
    greet(&s1, &s2);
    // so we can use s1 and s2 here they still owners, otherwise we couldn't
    println!("{} {}", s1, s2);

    // At a given time you can have either one mutable reference ot any number of
    // immutable references
    // references must always be valid.
}
// parameters are references to String
fn greet(g1: &String, g2: &String) {
    println!("{} {}", g1, g2);
}
