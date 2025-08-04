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
    StartsWith(String),
}

enum RegExResult {
    Ok,
    Fail,
    ImmediateFail,
}

struct RegExState<'a> {
    text: &'a str,
    current_chr_index: usize,
}

impl RegExPattern {
    fn check(&self, test_char: &char, state: &RegExState) -> RegExResult {
        use RegExPattern::*;
        use RegExResult::*;
        match self {
            Literal(c) => {
                if test_char == c {
                    Ok
                } else {
                    Fail
                }
            }
            Digit => {
                if matches!(test_char, '0'..='9') {
                    Ok
                } else {
                    Fail
                }
            }
            Alphanumeric => {
                if matches!(test_char, '0'..='9' | 'a'..='z' | 'A'..='Z' | '_') {
                    Ok
                } else {
                    Fail
                }
            }
            CharList { chars, positive } => {
                if chars.contains(test_char) == *positive {
                    Ok
                } else {
                    Fail
                }
            }
            StartsWith(string) => {
                if state.text.starts_with(string) {
                    Ok
                } else {
                    ImmediateFail
                }
            }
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
            '^' => RegExPattern::StartsWith(pattern_text[1..].to_string()),
            _ => RegExPattern::Literal(*char),
        };
        if let RegExPattern::StartsWith(_) = &pattern {
            patterns.push(pattern);
            return patterns;
        }
        patterns.push(pattern);
    }
    return patterns;
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let patterns = parse_pattern(pattern);
    if patterns.is_empty() {
        return true;
    }

    let mut pattern_index: usize = 0;
    let mut state = RegExState {
        text: input_line,
        current_chr_index: 0,
    };
    let input_line: Vec<char> = input_line.chars().collect();

    for (i, chr) in input_line.iter().enumerate() {
        state.current_chr_index = i;
        match patterns[pattern_index].check(chr, &state) {
            RegExResult::Ok => {
                pattern_index += 1;
                if pattern_index >= patterns.len() {
                    return true;
                }
            }
            RegExResult::Fail => {
                pattern_index = match patterns[0].check(&chr, &state) {
                    RegExResult::Ok => 1,
                    RegExResult::Fail => 0,
                    RegExResult::ImmediateFail => {
                        return false;
                    }
                }
            }
            RegExResult::ImmediateFail => {
                return false;
            }
        }
    }
    false
}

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
