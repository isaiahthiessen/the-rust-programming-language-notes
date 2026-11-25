use std::io; // prelude
use std::cmp::Ordering;
use rand::Rng;

fn main() {
  println!("Guess the number!");

  // mut --> mutable variable, they are immutable by default
  let secret_number = rand::thread_rng()
  .gen_range(1..=100);
  loop {
    println!("Please input your guess.");
    let mut guess = String::new();

    io::stdin()
      .read_line(&mut guess) // & is a reference - has safety rules built in that are bypassed by raw *pointers
      .expect("Failed to read line");
      // read_line returns a Result type Enum which can have variants Ok or Err
      // expect is like a catch - crashes program and prints the message passed as an arg to it

    let guess: u32 = match guess.trim().parse() { // re-declaring the same var name is known as "shadowing"
      Ok(num) => num,
      Err(_) => continue, // goes to the next loop iteration on any parse error result
    };

    println!("You guessed: {guess}"); // string substitution with a variable
    // you can also do it with expressions, e.g. println!("x = {x} and y + 2 = {}", y + 2);

    match guess.cmp(&secret_number) {
      Ordering::Less => println!("Too small!"),
      Ordering::Greater => println!("Too big!"),
      Ordering::Equal => {
        println!("You win!");
        break;
      },
    }
  }
}
