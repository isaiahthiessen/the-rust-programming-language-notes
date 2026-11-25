fn main() {
    let tup: (i32, f32, &str) = (500, 6.1, "foo"); // tuples can contain multiple types

    let (x, y, z) = tup; // destructuring assignment from a tuple

    println!("the value of x is {}", tup.0); // tuple element access
    println!("the value of y is {y}");
    println!("the value of z is {z}");
}
