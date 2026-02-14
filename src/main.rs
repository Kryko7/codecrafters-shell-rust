use core::str;
use std::{collections::HashSet, env, io::{self, Write}, os::unix::fs::PermissionsExt, path::Path, process::Command};

fn main() {
    let mut builtin_commands:HashSet<&str> = HashSet::new();
    let key = "PATH";
    builtin_commands.insert("echo");
    builtin_commands.insert("exit");
    builtin_commands.insert("type");
    builtin_commands.insert("pwd");
    builtin_commands.insert("cd");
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
        let rest = &parts[1..];
        match command {
            "type" => {
                for types in rest {
                    if builtin_commands.contains(*types) {
                        println!("{} is a shell builtin", *types);
                    } else {
                        let mut found = false;
                        match env::var_os(key) {
                            Some(paths) => {
                                for path in env::split_paths(&paths) {
                                    let full_path = path.join(*types);
                                    if full_path.is_file() {
                                        if let Ok(metadata) = full_path.metadata() {
                                            let permissions = metadata.permissions();

                                            if permissions.mode() & 0o111 != 0 {
                                                println!("{} is {}", *types, full_path.display());
                                                found = true;
                                                break;
                                            }
                                        }
                                    }
                                    if found {
                                        break;
                                    }
                                }
                            }
                            None => println!("{}: not found", *types),
                        }
                        if !found {
                            println!("{}: not found", *types);
                        }
                    }
                }
            }
            "echo" => {
                let rest = parts[1..].join(" ");
                println!("{}", rest);
            }
            "exit" => {
                break;
            }
            "pwd" => {
                match env::current_dir() {
                    Ok(path) => println!("{}", path.display()),
                    Err(e) => eprintln!("Error retrieving path: {}", e),
                }
            }
            "cd" => {
                if rest[0] == "~" {
                    if let Some(home_dir) = dirs::home_dir() {
                        let _ = env::set_current_dir(home_dir.as_path());
                    } else {
                        eprintln!("cd: {}: cannot locate home directory", rest[0]);
                    }
                    continue;
                }
                let path = Path::new(rest[0]);
                if path.exists() {
                    let _ = env::set_current_dir(&path);
                } else {
                    println!("cd: {}: No such file or directory", rest[0]);
                }
            }
            _ => {
                let output = Command::new(command)
                    .args(rest)
                    .spawn();

                match output {
                    Ok(mut child) => {
                        child.wait().expect("Failed to wait on child");
                    }
                    Err(_) => {
                        println!("{}: command not found", command);
                    }
                };
            }
        }
    }
}
