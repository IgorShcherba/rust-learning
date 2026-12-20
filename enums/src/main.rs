fn main() {
    // enum IpAddrKind {
    //     V4,
    //     V6,
    // }

    // let four = IpAddrKind::V4;
    // let six = IpAddrKind::V6;

    // struct IpAddr {
    //     kind: IpAddrKind,
    //     address: String,
    // };

    // let home = IpAddr {
    //     kind: IpAddrKind::V4,
    //     address: String::from("127.0.0.1"),
    // };

    // let loopback = IpAddr {
    //     kind: IpAddrKind::V6,
    //     address: String::from("::1"),
    // };
    #[derive(Debug)]
    enum IpAddr {
        V4(String),
        V6(String),
    };

    let home = IpAddr::V4(String::from("127.0.0.1"));

    let loopback = IpAddr::V6(String::from("::1"));
    println!("{:?}", loopback);

    // Option Enum

    // there is no null value concept in Rust but there us a way to express that the value
    // is absent
    enum Option<T> {
        None,
        Some(T),
    };

    let mut some_number = Some(5);
    println!("some_number is {:?}", some_number);
    some_number = None;

    println!("{:#?}", some_number);
}
