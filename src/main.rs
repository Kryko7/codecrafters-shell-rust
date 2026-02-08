use std::io::Read;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    print!("$ ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    
    let command = input.trim();
    print!("{:?}: commad not found", command);
    io::stdout().flush().unwrap();
}
