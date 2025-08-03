use std::collections::HashSet;
use std::env;
use std::io;
use std::process;

enum RegExPattern {
    Literal(char),
    Digit,
    Alphanumeric,
    CharList {
        chars: HashSet<char>,
        positive: bool,
    },
}

impl RegExPattern {
    fn check(&self, test_char: &char) -> bool {
        match self {
            RegExPattern::Literal(c) => test_char == c,
            RegExPattern::Digit => matches!(test_char, '0'..='9'),
            RegExPattern::Alphanumeric => {
                matches!(test_char, '0'..='9' | 'a'..='z' | 'A'..='Z' | '_')
            }
            RegExPattern::CharList { chars, positive } => chars.contains(test_char) == *positive,
        }
    }
}

fn parse_pattern(pattern_text: &str) -> Vec<RegExPattern> {
    println!("Given pattern is {pattern_text}");
    let mut patterns = Vec::new();
    let mut pattern_iterator = pattern_text.chars();
    while let Some(char) = &pattern_iterator.next() {
        let pattern: RegExPattern = match char {
            '\\' => {
                let match_class_type = &pattern_iterator
                    .next()
                    .expect("Invalid regex: Usage of \\ without pattern class.");
                match match_class_type {
                    'd' => RegExPattern::Digit,
                    'w' => RegExPattern::Alphanumeric,
                    '\\' => RegExPattern::Literal('\\'),
                    _ => panic!("Invalid regex: Unknown pattern class \\{match_class_type}"),
                }
            }
            '[' => {
                let mut char_list = HashSet::new();
                let negation_or_char = &pattern_iterator
                    .next()
                    .expect("Invalid regex: Unclosed '['");
                let positive_list: bool;
                if *negation_or_char != '^' {
                    positive_list = true;
                    char_list.insert(*negation_or_char);
                } else {
                    positive_list = false;
                }

                let mut closing_brackets = false;
                while let Some(char) = &pattern_iterator.next() {
                    if *char == ']' {
                        closing_brackets = true;
                        break;
                    } else {
                        char_list.insert(*char);
                    }
                }

                if !closing_brackets {
                    panic!("Invalid regex: Unclosed '['")
                }

                RegExPattern::CharList {
                    chars: char_list,
                    positive: positive_list,
                }
            }
            _ => RegExPattern::Literal(*char),
        };

        match &pattern {
            RegExPattern::Literal(a) => println!("Literal {a}"),
            RegExPattern::Digit => println!("Digit"),
            RegExPattern::Alphanumeric => println!("Alphanumeric"),
            RegExPattern::CharList { chars, positive } => println!("CharList"),
        }
        patterns.push(pattern);
    }
    return patterns;
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let patterns = parse_pattern(pattern);
    let mut input_iter = input_line.chars();
    let mut patterns_iter = patterns.iter();
    while let Some(input_char) = &input_iter.next() {
        if let Some(pattern) = patterns_iter.next() {
            if pattern.check(input_char) {
                continue;
            } else {
                patterns_iter = patterns.iter();
                let first_pattern = patterns_iter.next().unwrap();
                if first_pattern.check(input_char) {
                    continue;
                } else {
                    patterns_iter = patterns.iter();
                }
            }
        } else {
            return true;
        }
    }
    return patterns_iter.next().is_none();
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
