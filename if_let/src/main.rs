use std::fmt::format;

#[derive(Debug)]
enum UsState {
    Alabama,
    Washington,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1900,
            UsState::Washington => year >= 1959,
        }
    }
}
// fn describe_state_quarter(coin: Coin) -> Option<String> {
//     let state = if let Coin::Quarter(state) = coin {
//         state
//     } else {
//         return None;
//     };

//     if state.existed_in(1900) {
//         Some(format!("{state:?} is pretty old"))
//     } else {
//         Some(format!("{state:?} is relatively new"))
//     }
// }

fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old"))
    } else {
        Some(format!("{state:?} is relatively new"))
    }
}
fn main() {
    let description = describe_state_quarter(Coin::Quarter(UsState::Alabama));
    let description = describe_state_quarter(Coin::Quarter(UsState::Washington));
    println!("{description:?}");
}
