pub fn run(input: &[u32]) -> Vec<i32> {
    let mut stack: Vec<u32> = vec![];
    let mut result: Vec<i32> = vec![];
    for &el in input.iter().rev() {
        if result.is_empty() {
            stack.push(el);
            result.insert(0, -1);
        } else {
            while stack.last().is_some() && *stack.last().unwrap() < el {
                stack.pop();
            }
            if let Some(&last) = stack.last() {
                if last > el {
                    result.insert(0, last as i32);
                    stack.push(el);
                }
            } else {
                stack.push(el);
                result.insert(0, -1);
            }
        }
    }
    result
}

mod tests {
    use super::*;
    #[test]
    fn test_next_largest_nums() {
        let input = [5, 2, 4, 6, 1];
        assert_eq!(run(&input), [6, 4, 6, -1, -1])
    }
}
