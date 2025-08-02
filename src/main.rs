use std::collections::HashSet;
use std::env;
use std::io;
use std::process;

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    match pattern {
        "\\d" => {
            for char in input_line.chars() {
                // Could have used ".is_numeric()" but better to implement myself
                match char {
                    '0'..='9' => return true,
                    _ => continue,
                }
            }
            return false;
        }
        "\\w" => {
            for char in input_line.chars() {
                match char {
                    'a'..='z' | 'A'..='Z' | '0'..='9' | '_' => return true,
                    _ => continue,
                }
            }
            return false;
        }
        _ if pattern.starts_with('[') && pattern.ends_with(']') => {
            let is_negative = pattern.starts_with("[^");
            let chars_starting_index = if is_negative { 2 } else { 1 };
            let listed_chars: HashSet<_> = pattern[chars_starting_index..pattern.len() - 1]
                .chars()
                .collect();
            for char in input_line.chars() {
                if listed_chars.contains(&char) != is_negative {
                    return true;
                }
            }
            return false;
        }
        _ if pattern.chars().count() == 1 => {
            println!("Literal match");
            return input_line.contains(pattern);
        }
        _ => panic!("Unhandled pattern: {}", pattern),
    }
}
// if pattern.chars().count() == 1 {
//     println!("Literal match");
//     return input_line.contains(pattern);
// }
// else if pattern == "\\d" {
//     println!("Digit match");
//     for char in input_line.chars() {
//         // Could have used ".is_numeric()" but better to implement myself
//         match char {
//             '0'..='9' => continue,
//             _ => return false,
//         }
//     }
//     return true
// }
// else {
//     panic!("Unhandled pattern: {}", pattern)
// }

// Usage: echo <input_text> | your_program.sh -E <pattern>
fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    eprintln!("Logs from your program will appear here!");

    if env::args().nth(1).unwrap() != "-E" {
        println!("Expected first argument to be '-E'");
        process::exit(1);
    }

    let pattern = env::args().nth(2).unwrap();
    let mut input_line = String::new();

    io::stdin().read_line(&mut input_line).unwrap();
    let clean_input = input_line.trim();

    // Uncomment this block to pass the first stage
    if match_pattern(clean_input, &pattern) {
        process::exit(0)
    } else {
        process::exit(1)
    }
}
