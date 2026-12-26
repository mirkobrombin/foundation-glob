//! Prints random patterns with paths, each after a plus when the pattern
//! stands for it and after a minus otherwise, as the globset crate says.
//!
//! That crate counts bytes, so letters of two bytes stand only in patterns
//! without question marks and brackets.

use globset::GlobBuilder;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % limit as u64) as usize
    }

    fn pick(&mut self, from: &[&str]) -> String {
        from[self.below(from.len())].into()
    }
}

fn piece(random: &mut Random, depth: usize) -> String {
    match random.below(12) {
        0..=4 => random.pick(&["a", "b", "c", "é", "."]),
        5 => "?".into(),
        6 | 7 => "*".into(),
        8 => random.pick(&["[ab]", "[a-c]", "[!a]", "[]a]", "[!]a]", "[a-]", "[b-cx]"]),
        9 => "\\*".into(),
        10 if depth < 2 => {
            let parts: Vec<String> = (0..random.below(3) + 1)
                .map(|_| (0..random.below(3)).map(|_| piece(random, depth + 1)).collect())
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        _ => "a".into(),
    }
}

fn part(random: &mut Random) -> String {
    if random.below(4) == 0 {
        return "**".into();
    }
    (0..random.below(3) + 1).map(|_| piece(random, 0)).collect()
}

fn path(random: &mut Random, letters: &[&str]) -> String {
    let parts: Vec<String> = (0..random.below(4) + 1)
        .map(|_| (0..random.below(3) + 1).map(|_| random.pick(letters)).collect())
        .collect();
    parts.join("/")
}

/// Tells whether stars follow each other within braces or beyond two, where
/// that crate has rules of its own.
fn is_odd(pattern: &str) -> bool {
    let mut depth = 0;
    let mut last = ' ';
    for one in pattern.chars() {
        match one {
            '{' => depth += 1,
            '}' => depth -= 1,
            '*' if last == '*' && depth > 0 => return true,
            _ => {}
        }
        last = one;
    }
    pattern.contains("***")
}

fn main() {
    let mut random = Random(88172645463325252);
    let mut count = 0;
    while count < 700 {
        let pattern = (0..random.below(3) + 1).map(|_| part(&mut random)).collect::<Vec<_>>().join("/");
        let bytes = pattern.contains(['?', '[']);
        if is_odd(&pattern) || bytes && pattern.contains('é') {
            continue;
        }
        let matcher = GlobBuilder::new(&pattern)
            .literal_separator(true)
            .backslash_escape(true)
            .empty_alternates(true)
            .build()
            .unwrap()
            .compile_matcher();
        let letters = ["a", "b", "c", ".", "*", if bytes { "x" } else { "é" }];
        let mut fields = vec![pattern];
        let (mut yes, mut no) = (0, 0);
        for _ in 0..400 {
            let path = path(&mut random, &letters);
            let is_match = matcher.is_match(&path);
            let seen = if is_match { &mut yes } else { &mut no };
            let field = format!("{}{}", if is_match { "+" } else { "-" }, path);
            if *seen < 4 && !fields.contains(&field) {
                *seen += 1;
                fields.push(field);
            }
        }
        println!("{}", fields.join("\t"));
        count += 1;
    }
}
