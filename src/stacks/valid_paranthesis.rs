use std::collections::{HashMap, HashSet};

pub fn run(input: &str) -> bool {
    let mut hash_set: HashSet<char> = ['}', ']', ')'].into();
    let mut map: HashMap<char, char> = [('{', '}'), ('[', ']'), ('(', ')')].into();
    let mut stack: Vec<char> = Vec::new();
    let is_closing = |ref c| hash_set.contains(c);
    for c in input.chars() {
        if is_closing(c) {
            if stack.is_empty() {
                return false;
            }
            let matching = stack.pop().unwrap();
            if c == *map.get(&matching).unwrap() {
                continue;
            }
            return false;
        } else {
            stack.push(c);
        }
    }
    stack.is_empty()
}

mod tests {
    use super::*;
    #[test]
    fn test_valid_paranthesis() {
        let input = "{}";
        assert_eq!(run(&input), true);
        let input = "{{}";
        assert_eq!(run(&input), false);
        let input = "([]{})";
        assert_eq!(run(&input), true);
        let input = "([]]{)}";
        assert_eq!(run(&input), false);
    }
}
