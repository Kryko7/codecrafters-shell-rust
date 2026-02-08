use std::{collections::HashSet, io::{self, Write}};


let mut builtin_commands:HashSet<&str> = HashSet::new();
builtin_commands.insert("echo");
builtin_commands.insert("exit");
builtin_commands.insert("type");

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
            "type" => {
                let rest = parts[1..].join(" ");
                if builtin_commands.contains(rest) {
                    println!("{} is a shell builtin", rest);
                } else {
                    println!("{}: not found", rest);
                }
            }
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
