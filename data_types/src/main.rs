fn main() {
    // Scalar types:
    // Integer - signed or unsigned: i8, i16, i32, i64, i128, isize
    let _inum = -32;
    // Floating point numbers: f32 and f64 (32 or 64 bits in size)
    let _fnum = 0.23;
    // Boolean: true false
    let _t: bool = true;
    // Character type - Unicode scalar values: char (4 bytes in size)
    let _c: char = 'Z'; // chars have single quotation marks!

    // Compound types:

    // Tuple - can hold differnet types items, fixed length
    let _tup = (500, 4.5, "Hey");
    let tup2 = ([1, 3], [3, 4]);
    println!("{}", tup2.0[0]);

    let mut x = (1, 2);
    x.0 = 34;
    println!("{}", x.0);

    // Array - all elements of same type, fixed length
    let arr = [1, 2, 3];
    println!("{}", arr[0]);

    let _arr5: [i32; 5] = [2, 3, 4, 5, 4];
}
