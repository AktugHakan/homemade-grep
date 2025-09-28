use std::collections::HashSet;
use std::fmt::Display;

/// Abstract Syntax Tree (AST) for a regex
#[derive(Debug)]
pub enum RegexAST {
    Alternation(Box<RegexAST>, Box<RegexAST>), // |
    Concat(Box<RegexAST>, Box<RegexAST>),      // AB
    ZeroOrMore(Box<RegexAST>),                 // *
    OneOrMore(Box<RegexAST>),                  // +
    Optional(Box<RegexAST>),                   // ?
    Repeat {
        node: Box<RegexAST>,
        min: usize,
        max: Option<usize>,
    }, // {m,n}
    Dot,                                       // .
    CharClass {
        chars: HashSet<char>,
        positive: bool,
    }, // [abc], [^abc]
    Literal(char),                             // a, b, c, ...
    Group(Box<RegexAST>),                      // ( ... )
    StartAnchor,                               // ^
    EndAnchor,                                 // $
    Empty,
}

impl RegexAST {
    /// Test if the entire string matches this regex pattern
    pub fn is_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        self.match_at(&chars, 0).contains(&chars.len())
    }

    /// Test if the regex pattern matches at any position in the string
    pub fn find_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        for start in 0..=chars.len() {
            if !self.match_at(&chars, start).is_empty() {
                return true;
            }
        }
        false
    }

    /// Returns a set of positions where matching could end after starting at `pos`
    /// An empty set means no match is possible from this position
    fn match_at(&self, chars: &[char], pos: usize) -> HashSet<usize> {
        match self {
            RegexAST::Empty => {
                let mut result = HashSet::new();
                result.insert(pos);
                result
            }

            RegexAST::StartAnchor => {
                let mut result = HashSet::new();
                if pos == 0 {
                    result.insert(pos);
                }
                result
            }

            RegexAST::EndAnchor => {
                let mut result = HashSet::new();
                if pos == chars.len() {
                    result.insert(pos);
                }
                result
            }

            RegexAST::Literal(c) => {
                let mut result = HashSet::new();
                if pos < chars.len() && chars[pos] == *c {
                    result.insert(pos + 1);
                }
                result
            }

            RegexAST::Dot => {
                let mut result = HashSet::new();
                if pos < chars.len() {
                    result.insert(pos + 1);
                }
                result
            }

            RegexAST::CharClass {
                chars: char_set,
                positive,
            } => {
                let mut result = HashSet::new();
                if pos < chars.len() {
                    let ch = chars[pos];
                    let in_set = char_set.contains(&ch);
                    if (*positive && in_set) || (!*positive && !in_set) {
                        result.insert(pos + 1);
                    }
                }
                result
            }

            RegexAST::Concat(left, right) => {
                let mut result = HashSet::new();
                let left_matches = left.match_at(chars, pos);
                for &left_end in &left_matches {
                    let right_matches = right.match_at(chars, left_end);
                    result.extend(right_matches);
                }
                result
            }

            RegexAST::Alternation(left, right) => {
                let mut result = left.match_at(chars, pos);
                result.extend(right.match_at(chars, pos));
                result
            }

            RegexAST::Optional(node) => {
                let mut result = HashSet::new();
                result.insert(pos); // Match zero occurrences
                result.extend(node.match_at(chars, pos)); // Match one occurrence
                result
            }

            RegexAST::ZeroOrMore(node) => {
                let mut result = HashSet::new();
                result.insert(pos); // Match zero occurrences

                let mut current_positions = HashSet::new();
                current_positions.insert(pos);

                loop {
                    let mut new_positions = HashSet::new();
                    for &current_pos in &current_positions {
                        new_positions.extend(node.match_at(chars, current_pos));
                    }

                    if new_positions.is_empty() || new_positions.is_subset(&result) {
                        break;
                    }

                    result.extend(&new_positions);
                    current_positions = new_positions;
                }

                result
            }

            RegexAST::OneOrMore(node) => {
                let mut result = HashSet::new();

                // Must match at least once
                let first_matches = node.match_at(chars, pos);
                if first_matches.is_empty() {
                    return result; // No match possible
                }

                result.extend(&first_matches);

                // Then apply zero-or-more logic
                let mut current_positions = first_matches;

                loop {
                    let mut new_positions = HashSet::new();
                    for &current_pos in &current_positions {
                        new_positions.extend(node.match_at(chars, current_pos));
                    }

                    if new_positions.is_empty() || new_positions.is_subset(&result) {
                        break;
                    }

                    result.extend(&new_positions);
                    current_positions = new_positions;
                }

                result
            }

            RegexAST::Group(node) => node.match_at(chars, pos),

            RegexAST::Repeat { node, min, max } => {
                // This is a more complex case - implement based on min/max counts
                let mut result = HashSet::new();

                if *min == 0 {
                    result.insert(pos); // Can match zero times
                }

                let mut current_positions = HashSet::new();
                current_positions.insert(pos);

                for count in 1..=max.unwrap_or(100) {
                    // Cap at 100 to avoid infinite loops
                    let mut new_positions = HashSet::new();
                    for &current_pos in &current_positions {
                        new_positions.extend(node.match_at(chars, current_pos));
                    }

                    if new_positions.is_empty() {
                        break;
                    }

                    if count >= *min {
                        result.extend(&new_positions);
                    }

                    if max.is_some() && count >= max.unwrap() {
                        break;
                    }

                    current_positions = new_positions;
                }

                result
            }
        }
    }

    /// Pretty print the AST with tree structure
    pub fn pretty_print(&self) {
        self.pretty_print_helper("", "", true);
    }

    fn pretty_print_helper(&self, prefix: &str, child_prefix: &str, is_last: bool) {
        let connector = if is_last { "└── " } else { "├── " };

        match self {
            RegexAST::Alternation(left, right) => {
                println!("{}{}{}", prefix, connector, "ALTERNATION (|)");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                left.pretty_print_helper(&new_prefix, &new_prefix, false);
                right.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::Concat(left, right) => {
                println!("{}{}{}", prefix, connector, "CONCAT");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                left.pretty_print_helper(&new_prefix, &new_prefix, false);
                right.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::ZeroOrMore(node) => {
                println!("{}{}{}", prefix, connector, "ZERO_OR_MORE (*)");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                node.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::OneOrMore(node) => {
                println!("{}{}{}", prefix, connector, "ONE_OR_MORE (+)");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                node.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::Optional(node) => {
                println!("{}{}{}", prefix, connector, "OPTIONAL (?)");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                node.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::Repeat { node, min, max } => {
                let max_str = max.map_or("∞".to_string(), |m| m.to_string());
                println!(
                    "{}{}{}",
                    prefix,
                    connector,
                    format!("REPEAT {{{},{}}} ", min, max_str)
                );
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                node.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::Group(node) => {
                println!("{}{}{}", prefix, connector, "GROUP ( ... )");
                let new_prefix =
                    format!("{}{}", child_prefix, if is_last { "    " } else { "│   " });
                node.pretty_print_helper(&new_prefix, &new_prefix, true);
            }
            RegexAST::CharClass { chars, positive } => {
                let chars_str: String = chars.iter().collect();
                println!(
                    "{}{}{}",
                    prefix,
                    connector,
                    format!(
                        "CHAR_CLASS [{}{}] ",
                        if *positive { "" } else { "^" },
                        chars_str
                    )
                );
            }
            RegexAST::Literal(c) => {
                println!("{}{}{}", prefix, connector, format!("LITERAL '{}'", c));
            }
            RegexAST::Dot => {
                println!("{}{}{}", prefix, connector, "DOT (.)");
            }
            RegexAST::StartAnchor => {
                println!("{}{}{}", prefix, connector, "START_ANCHOR (^)");
            }
            RegexAST::EndAnchor => {
                println!("{}{}{}", prefix, connector, "END_ANCHOR ($)");
            }
            RegexAST::Empty => {
                println!("{}{}{}", prefix, connector, "EMPTY");
            }
        }
    }
}

impl<T: Display> From<T> for RegexAST {
    fn from(value: T) -> Self {
        let chars: Vec<char> = value.to_string().chars().collect();
        *RegexAST::parse_alternation(&chars)
    }
}

impl RegexAST {
    /// Entry: lowest precedence → look for top-level `|`

    fn parse_alternation(regex: &[char]) -> Box<Self> {
        let mut depth = 0;
        for (i, ch) in regex.iter().enumerate() {
            match *ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                '|' if depth == 0 => {
                    let left = Self::parse_alternation(&regex[..i]);
                    let right = Self::parse_alternation(&regex[i + 1..]);
                    return Box::new(Self::Alternation(left, right));
                }
                _ => {}
            }
        }
        Self::parse_concat(regex)
    }

    /// Next precedence: concatenation (implicit, just putting things together)
    fn parse_concat(regex: &[char]) -> Box<Self> {
        if regex.is_empty() {
            return Box::new(Self::Empty);
        }

        let (left, cursor) = Self::parse_repeat(regex);

        // If we've consumed the entire input, just return the left node
        if cursor >= regex.len() {
            return left;
        }

        // Otherwise, parse the rest and create a concatenation
        let right = Self::parse_concat(&regex[cursor..]);

        // Avoid creating Concat with Empty on the right
        match *right {
            Self::Empty => left,
            _ => Box::new(Self::Concat(left, right)),
        }
    }

    /// Next precedence: repetition (*, +, ?)
    fn parse_repeat(regex: &[char]) -> (Box<Self>, usize) {
        if regex.is_empty() {
            panic!("Unexpected empty regex in parse_repeat");
        }

        // Parse the atom first
        let (mut node, mut cursor) = Self::parse_atom(regex);

        // Then check trailing repeat operators

        if cursor < regex.len() {
            match regex[cursor] {
                '*' => {
                    node = Box::new(Self::ZeroOrMore(node));
                    cursor += 1;
                }
                '+' => {
                    node = Box::new(Self::OneOrMore(node));
                    cursor += 1;
                }
                '?' => {
                    node = Box::new(Self::Optional(node));
                    cursor += 1;
                }
                // TODO: Add { } support!
                _ => (),
            }
        }

        (node, cursor)
    }

    /// Atoms = literals, groups, char classes, dot, anchors
    fn parse_atom(regex: &[char]) -> (Box<Self>, usize) {
        if regex.is_empty() {
            panic!("Unexpected empty atom");
        }

        match regex[0] {
            '^' => (Box::new(Self::StartAnchor), 1),
            '$' => (Box::new(Self::EndAnchor), 1),
            '\\' => {
                // Handle backslash escapes
                if regex.len() < 2 {
                    panic!("Incomplete escape sequence");
                }
                match regex[1] {
                    // Known character classes
                    'd' => {
                        // \d = digits [0-9]
                        let mut chars = HashSet::new();
                        for c in '0'..='9' {
                            chars.insert(c);
                        }
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: true,
                            }),
                            2,
                        )
                    }
                    'D' => {
                        // \D = non-digits [^0-9]
                        let mut chars = HashSet::new();
                        for c in '0'..='9' {
                            chars.insert(c);
                        }
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: false,
                            }),
                            2,
                        )
                    }
                    'w' => {
                        // \w = word characters [a-zA-Z0-9_]
                        let mut chars = HashSet::new();
                        for c in 'a'..='z' {
                            chars.insert(c);
                        }
                        for c in 'A'..='Z' {
                            chars.insert(c);
                        }
                        for c in '0'..='9' {
                            chars.insert(c);
                        }
                        chars.insert('_');
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: true,
                            }),
                            2,
                        )
                    }
                    'W' => {
                        // \W = non-word characters [^a-zA-Z0-9_]
                        let mut chars = HashSet::new();
                        for c in 'a'..='z' {
                            chars.insert(c);
                        }
                        for c in 'A'..='Z' {
                            chars.insert(c);
                        }
                        for c in '0'..='9' {
                            chars.insert(c);
                        }
                        chars.insert('_');
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: false,
                            }),
                            2,
                        )
                    }
                    's' => {
                        // \s = whitespace [ \t\n\r\f\v]
                        let mut chars = HashSet::new();
                        chars.insert(' ');
                        chars.insert('\t');
                        chars.insert('\n');
                        chars.insert('\r');
                        chars.insert('\x0C'); // form feed
                        chars.insert('\x0B'); // vertical tab
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: true,
                            }),
                            2,
                        )
                    }
                    'S' => {
                        // \S = non-whitespace [^ \t\n\r\f\v]
                        let mut chars = HashSet::new();
                        chars.insert(' ');
                        chars.insert('\t');
                        chars.insert('\n');
                        chars.insert('\r');
                        chars.insert('\x0C'); // form feed
                        chars.insert('\x0B'); // vertical tab
                        (
                            Box::new(Self::CharClass {
                                chars,
                                positive: false,
                            }),
                            2,
                        )
                    }
                    // Escaped special characters
                    c @ ('\\' | '.' | '*' | '+' | '?' | '|' | '(' | ')' | '[' | ']' | '{' | '}'
                    | '^' | '$') => (Box::new(Self::Literal(c)), 2),
                    // Any other character after backslash is treated literally
                    c => (Box::new(Self::Literal(c)), 2),
                }
            }
            '(' => {
                // find matching ')'
                let mut depth = 1;
                for i in 1..regex.len() {
                    match regex[i] {
                        '(' => depth += 1,
                        ')' => {
                            depth -= 1;
                            if depth == 0 {
                                let inner = &regex[1..i];
                                let parsed = Self::parse_alternation(inner);
                                return (Box::new(Self::Group(parsed)), i + 1);
                            }
                        }
                        _ => {}
                    }
                }
                panic!("Unclosed group");
            }
            '.' => (Box::new(Self::Dot), 1),
            '[' => {
                // very naive char class parser
                let mut chars = HashSet::new();
                let mut positive = true;
                let mut i = 1;
                if regex.get(1) == Some(&'^') {
                    positive = false;
                    i = 2;
                }
                while i < regex.len() && regex[i] != ']' {
                    chars.insert(regex[i]);
                    i += 1;
                }
                (Box::new(Self::CharClass { chars, positive }), i + 1)
            }
            c => (Box::new(Self::Literal(c)), 1),
        }
    }

    pub fn test_string(&self, text: &str) -> bool {
        self.find_match(text)
    }
}
