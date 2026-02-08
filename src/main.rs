use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        
        let params: Vec<&str> = input.split(" ")
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        let command = params[0];
        if command == "exit" {
            break;
        }
        println!("{}: command not found", command);
    }
}
