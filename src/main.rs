use std::collections::HashSet;
use std::env;
use std::io;
use std::process;

mod regex;
enum RegExPattern {
    Literal(char),
    Digit,
    Alphanumeric,
    CharList {
        chars: HashSet<char>,
        positive: bool,
    },
    StartsWith(Vec<char>),
    EndsWith(Vec<char>),
}

enum RegExResult {
    Match,     // Char dependant match (move on to next char)
    MetaMatch, // Char independant match (like startsWith)
    Fail,
    ImmediateFail,
}

struct RegExState<'a> {
    text: &'a Vec<char>,
    cursor: usize,
}

impl RegExPattern {
    fn check(&self, state: &RegExState) -> RegExResult {
        use RegExPattern::*;
        use RegExResult::*;
        match self {
            Literal(c) => {
                if state.text[state.cursor] == *c {
                    Match
                } else {
                    Fail
                }
            }
            Digit => {
                if matches!(state.text[state.cursor], '0'..='9') {
                    Match
                } else {
                    Fail
                }
            }
            Alphanumeric => {
                if matches!(state.text[state.cursor], '0'..='9' | 'a'..='z' | 'A'..='Z' | '_') {
                    Match
                } else {
                    Fail
                }
            }
            CharList { chars, positive } => {
                if chars.contains(&state.text[state.cursor]) == *positive {
                    Match
                } else {
                    Fail
                }
            }
            StartsWith(string) => {
                if state.text.starts_with(string) {
                    MetaMatch
                } else {
                    ImmediateFail
                }
            }
            EndsWith(string) => {
                if state.text.ends_with(string) {
                    MetaMatch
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
    if pattern_text.chars().last().unwrap() == '$' {
        patterns.push(RegExPattern::EndsWith(
            pattern_text[..pattern_text.len() - 1].chars().collect(),
        ));
        return patterns;
    }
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
            '^' => RegExPattern::StartsWith(pattern_text[1..].chars().collect()),
            '$' => RegExPattern::EndsWith(pattern_text[..pattern_text.len() - 1].chars().collect()),
            _ => RegExPattern::Literal(*char),
        };

        if let RegExPattern::StartsWith(_) | RegExPattern::EndsWith(_) = &pattern {
            patterns.push(pattern);
            return patterns;
        }

        patterns.push(pattern);
    }
    return patterns;
}

fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let parser = regex::RegexAST::from(pattern);
    println!("Parsed regex tree:");
    parser.pretty_print();
    println!("\nTesting string: '{}'", input_line);

    let result = parser.find_match(input_line);
    println!("Match result: {}", result);

    result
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
