pub fn run(input: &[u32], target: u32) -> i32 {
    let mut left = 0;
    let mut right = input.len() - 1;
    while left < right {
        let mid = (left + right) / 2 + 1;
        let el = input[mid];
        if el == target {
            return mid as i32;
        } else if el < input[right] {
            right = mid - 1;
        } else {
            left = mid;
        }
    }
    -1
}

mod tests {
    use super::*;
    #[test]
    fn test_rotated_sorted_array() {
        let input = [6, 7, 1, 2, 3, 4, 5];
        assert_eq!(run(&input, 1), 2);
    }
}
