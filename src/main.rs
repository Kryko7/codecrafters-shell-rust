use std::io::Read;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin()
        .read_exact(&mut input)
        .expect("Failed to read line");

    print!("{:?}: commad not found", input);
    io::stdout().flush().unwrap();
}
