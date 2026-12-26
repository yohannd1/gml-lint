use std::iter::Peekable;
pub use serde_json::Value;

/// Parses a JSON string, but more leniently, introducing fixes before passing it to
/// [`::serde_json::parse`]. See [`fix`].
pub fn parse(input: &str) -> serde_json::Result<Value> {
    let fixed = fix(input);
    serde_json::from_str(&fixed)
}

/// Fixes a JSON string so it can parse more easily.
///
/// Why does not `serde_json` support this natively??
pub fn fix(input: &str) -> String {
    let mut ret = String::new();
    ret.reserve(input.len());

    let mut in_string = false;
    let mut it = input.chars().peekable();
    while let Some(&c) = it.peek() {
        if in_string {
            match c {
                '\\' => {
                    ret.push(c);
                    _ = it.next();
                    if let Some(&c) = it.peek() {
                        ret.push(c);
                    }
                }
                '"' => {
                    ret.push(c);
                    in_string = false;
                }
                _ => ret.push(c),
            }
        } else {
            match c {
                '"' => {
                    ret.push(c);
                    in_string = true;
                }
                ',' => {
                    match next_non_space(it.clone()) {
                        Some('}' | ']') => {} // do nothing, skip
                        _ => ret.push(c),
                    }
                }
                _ => ret.push(c),
            }
        }

        // advance
        _ = it.next();
    }

    ret
}

fn next_non_space<I: Iterator<Item = char>>(mut s: Peekable<I>) -> Option<char> {
    _ = s.next();
    for c in s {
        if !matches!(c, ' ' | '\t' | '\n' | '\r') {
            return Some(c);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_removal() {
        assert_eq!(&fix(r#"{"a":[1,2,3,4,]}"#), r#"{"a":[1,2,3,4]}"#);
        assert_eq!(&fix(r#"{"a":"b","c":"d",}"#), r#"{"a":"b","c":"d"}"#);
    }

    #[test]
    fn test_nonspace() {
        fn nns(s: &str) -> Option<char> {
            next_non_space(s.chars().peekable())
        }

        assert_eq!(nns("   f"), Some('f'));
        assert_eq!(nns("\n\nX"), Some('X'));
        assert_eq!(nns(""), None);
        assert_eq!(nns("\r\r\t\n  \n"), None);
        assert_eq!(nns("\r\nhi"), Some('h'));
    }
}
