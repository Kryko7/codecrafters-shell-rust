use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        
        let (mut command, mut rest) = input.split_once(" ").unwrap();

        command = command.trim();
        rest = rest.trim();
        match command {
            "echo" => {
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
