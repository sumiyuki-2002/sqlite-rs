use std::io::{self, Write};

fn main() {
    loop {
        print!("sqlite-rs > ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input.starts_with('.') {
            match input {
                ".exit" => break,
                _ => println!("Unrecognized command: {}", input),
            }
            continue;
        }

        println!("SQL: {}", input);
    }
}
