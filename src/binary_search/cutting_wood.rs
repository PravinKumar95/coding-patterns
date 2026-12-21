pub fn has_minimum_wood(input: &[u32], height: u32, k: u32) -> bool {
    let mut total = 0;
    for &el in input {
        if el > height {
            total += el - height;
        }
    }
    total > k
}

pub fn run(input: Vec<u32>, k: u32) -> u32 {
    let mut left = 0;
    let mut right = input.iter().max().unwrap().to_owned();
    while left < right {
        let mid = (left + right) / 2 + 1;
        if has_minimum_wood(&input, mid, k) {
            left = mid;
        } else {
            right = mid - 1;
        }
    }
    left
}

mod tests {
    use super::*;

    #[test]
    fn test_has_minimun_wood() {
        let input = [2, 6, 3, 8];
        assert_eq!(has_minimum_wood(&input, 3, 7), true);
    }
    #[test]
    fn test_cutting_wood() {
        let input = [2, 6, 3, 8];
        let k = 7;
        assert_eq!(run(input.to_vec(), k), 3);
    }
}
