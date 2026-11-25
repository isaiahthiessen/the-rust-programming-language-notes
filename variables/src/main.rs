fn main() {
    let x = 5; // with mut, this program won't even compile
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("three hours in seconds: {THREE_HOURS_IN_SECONDS}")
    /**
     rules with constants:
     - must include a type annotation
     - can't use mut
     - can be declared in the global scope, unlike let
    */
}