// fn add_suffix(mut s: String) -> String {
//     s.push_str(" world");
//     s
// }

fn move_box(b: Box<i32>) {}

fn main() {
    // Ownership is a discipline of heap management
    // All heap data must be own by exactly one variable
    // Rust deallocates heap data once its owner goes out of scope
    // Ownership can be transferred by moves, which happen on assignments and function calls
    // Heap data can only be accessed through its current owner, not a previous owner.

    // // s owns Hello
    // let s = String::from("Hello");
    // // Hello moved to add_suffix's s parameter
    // let new_s = add_suffix(s);

    // println!("{new_s}");

    // let st = String::from("hello");
    // let s2;
    // let b = false;
    // if b {
    //     s2 = st;
    //     println!("{}", s2);
    // }
    // println!("{}", st);

    let b = Box::new(0);
    move_box(b);
    let b2 = b;
}
