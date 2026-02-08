use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let input_trimmed = input.trim();
        
        let parts: Vec<&str> = input_trimmed.split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        let command = parts[0];
        match command {
            "echo" => {
                let rest = parts[1..].join(" ");
                println!("{}", rest);
            }
            "exit" => {
                break;
            }
            _ => {
                println!("{}: command not found", command);
            }
        }
    }
}
