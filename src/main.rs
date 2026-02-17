use core::str;
use std::{collections::HashSet, env, fs::OpenOptions, io::{self, Write}, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, process::{Command, Stdio}};


#[derive(PartialEq)]
enum Redirection {
    RedirectStdout,
    RedirectStderr,
    AppendStdout,
    AppendStderr,
}

struct Redirections {
    redirection: Redirection,
    path: PathBuf,
}

fn write_redirection(redirection: &Redirections, is_err: bool, content: &str) -> std::io::Result<()> {
    if is_err {
        if redirection.redirection == Redirection::RedirectStderr {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(redirection.path.clone())?;
            writeln!(file, "{}", content)?;
            std::io::Result::Ok(())
        } else if redirection.redirection == Redirection::AppendStderr {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .append(true)
                .open(redirection.path.clone())?;
            writeln!(file, "{}", content)?;
            std::io::Result::Ok(())
        } else {
            if redirection.redirection == Redirection::RedirectStdout {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(redirection.path.clone())?;
                writeln!(file, "{}", "")?;
            } else if redirection.redirection == Redirection::AppendStdout {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(true)
                    .open(redirection.path.clone())?;
                writeln!(file, "{}", "")?;
            }
            Err(io::Error::new(io::ErrorKind::Other, "Not a matching redirection"))
        }
    } else {
        if redirection.redirection == Redirection::RedirectStdout {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(redirection.path.clone())?;
            writeln!(file, "{}", content)?;
            std::io::Result::Ok(())
        } else if redirection.redirection == Redirection::AppendStdout {
            let mut file = OpenOptions::new()
                .write(true)
                .create(true)
                .append(true)
                .open(redirection.path.clone())?;
            writeln!(file, "{}", content)?;
            std::io::Result::Ok(())
        } else {
            if redirection.redirection == Redirection::RedirectStderr {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(redirection.path.clone())?;
                writeln!(file, "{}", "")?;
            } else if redirection.redirection == Redirection::AppendStderr {
                let mut file = OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(true)
                    .open(redirection.path.clone())?;
                writeln!(file, "{}", "")?;
            } 
            Err(io::Error::new(io::ErrorKind::Other, "Not a matching redirection"))
        }
    }
}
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
        
        let parts: Vec<String> = scanner(input_trimmed);

        if parts.is_empty() {
            continue;
        }

        let command: &str = &parts[0];
        let mut redirections: Vec<Redirections> = Vec::new();
        let mut rest_refs: Vec<&str> = Vec::new();
        let mut it = parts[1..].iter().peekable();
        while let Some(s) = it.next() {
            if s == ">" || s == "1>" {
                if let Some(next_val) = it.next() {
                    redirections.push(Redirections{
                        redirection: Redirection::RedirectStdout,
                        path: PathBuf::from(next_val),
                    })
                } else {
                    rest_refs.push(s.as_str());
                }
            } else if s == "2>" {
                if let Some(next_val) = it.next() {
                    redirections.push(Redirections{
                        redirection: Redirection::RedirectStderr,
                        path: PathBuf::from(next_val),
                    })
                } else {
                    rest_refs.push(s.as_str());
                }
            } else if s == ">>" || s == "1>>" {
                if let Some(next_val) = it.next() {
                    redirections.push(Redirections{
                        redirection: Redirection::AppendStdout,
                        path: PathBuf::from(next_val),
                    })
                } else {
                    rest_refs.push(s.as_str());
                }
            } else if s == "2>>" {
                if let Some(next_val) = it.next() {
                    redirections.push(Redirections{
                        redirection: Redirection::AppendStderr,
                        path: PathBuf::from(next_val),
                    })
                } else {
                    rest_refs.push(s.as_str());
                }
            } else {
                rest_refs.push(s.as_str())
            }
        }
        let rest: &[&str] = &rest_refs;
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
                                                let mut redirected = false;
                                                let content =  format!("{} is {}", *types, full_path.display());
                                                for redir in &redirections {
                                                    if write_redirection(redir, false, &content).is_ok() {
                                                        redirected = true;
                                                    }
                                                }
                                                if !redirected {
                                                    println!("{}", content);
                                                }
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
                            None => todo!()
                        }
                        if !found {
                            let mut redirected = false;
                            let content =  format!("{}: not found", *types);
                            for redir in &redirections {
                                if write_redirection(redir, true, &content).is_ok() {
                                    redirected = true;
                                }
                            }
                            if !redirected {
                                println!("{}", content);
                            }
                        }
                    }
                }
            }
            "echo" => {
                let content = rest_refs.join(" ");
                let mut redirected = false;
                for redir in &redirections {
                    if write_redirection(redir, false, &content).is_ok() {
                        redirected = true;
                    }
                }
                if !redirected {
                    println!("{}", content);
                }
            }
            "exit" => {
                break;
            }
            "pwd" => {
                match env::current_dir() {
                    Ok(path) => {
                        let content = format!("{}", path.display());
                        let mut redirected = false;
                        for redir in &redirections {
                            if write_redirection(redir, false, &content).is_ok() {
                                redirected = true;
                            }
                        }
                        if !redirected {
                            println!("{}", content);
                        }
                    }
                    Err(e) => {
                        let content = format!("Error retrieving path: {}", e);
                        let mut redirected = false;
                        for redir in &redirections {
                            if write_redirection(redir, true, &content).is_ok() {
                                redirected = true;
                            }
                        }
                        if !redirected {
                            println!("{}", content);
                        }
                    }
                }
            }
            "cd" => {
                if rest[0] == "~" {
                    if let Some(home_dir) = dirs::home_dir() {
                        let _ = env::set_current_dir(home_dir.as_path());
                    } else {
                        let content = format!("cd: {}: cannot locate home directory", rest[0]);
                        let mut redirected = false;
                        for redir in &redirections {
                            if write_redirection(redir, true, &content).is_ok() {
                                redirected = true;
                            }
                        }
                        if !redirected {
                            println!("{}", content);
                        }
                    }
                    continue;
                }
                let path = Path::new(rest[0]);
                if path.exists() {
                    let _ = env::set_current_dir(&path);
                } else {
                    let content = format!("cd: {}: No such file or directory", rest[0]);
                    let mut redirected = false;
                    for redir in &redirections {
                        if write_redirection(redir, true, &content).is_ok() {
                            redirected = true;
                        }
                    }
                    if !redirected {
                        println!("{}", content);
                    }
                }
            }
            _ => {
                let output = Command::new(command)
                    .args(rest)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn();

                match output {
                    Ok(child) => {
                        let output_data = child.wait_with_output().expect("Failed to wait on child");
                        let stdout = String::from_utf8_lossy(&output_data.stdout.trim_ascii_end());
                        let stderr = String::from_utf8_lossy(&output_data.stderr.trim_ascii_end());
                        
                        {
                            let mut redirected = false;
                            for redir in &redirections {
                                if write_redirection(redir, false, &stdout).is_ok() {
                                    redirected = true;
                                }
                            }
                            if !redirected && !stdout.is_empty() {
                                println!("{}", stdout);
                            }
                        }
                        {
                            let mut redirected = false;
                            for redir in &redirections {
                                if write_redirection(redir, true, &stderr).is_ok() {
                                    redirected = true;
                                }
                            }
                            if !redirected && !stderr.is_empty() {
                                println!("{}", stderr);
                            }
                        }
                    }
                    Err(_) => {
                        let content = format!("{}: command not found", command);
                        let mut redirected = false;
                        for redir in &redirections {
                            if write_redirection(redir, true, &content).is_ok() {
                                redirected = true;
                            }
                        }
                        if !redirected {
                            println!("{}", content);
                        }
                    }
                };
            }
        }
    }
}

fn scanner(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current_token = String::new();
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(inner) = chars.next() {
                    current_token.push(inner);
                }
            }
            '\'' => {
                while let Some(inner) = chars.next() {
                    if inner == '\'' {
                        break;
                    }
                    current_token.push(inner);
                }
            }
            '\"' => {
                while let Some(inner) = chars.next() {
                    if inner == '\"' {
                        break;
                    }
                    if inner == '\\' {
                        if let Some(escaped) = chars.next() {
                            current_token.push(escaped);
                        }
                    } else {
                        current_token.push(inner);
                    }
                }
            }
            ' ' | '\t' | '\n' | '\r' => {
                if !current_token.is_empty() {
                    tokens.push(current_token);
                    current_token = String::new();
                }
            }
            _ => {
                current_token.push(c);
            }
        }
    }

    if !current_token.is_empty() {
        tokens.push(current_token);
    }

    tokens
}
