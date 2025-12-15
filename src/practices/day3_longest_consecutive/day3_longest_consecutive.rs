use std::collections::HashSet;

pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
    let nums_set = nums.iter().cloned().collect::<HashSet<i32>>();
    let mut longest = 0;

    for &num in &nums_set {
        if !nums_set.contains(&(num - 1)) {
            let mut long = 1;
            let mut current_num = num;
            while nums_set.contains(&(current_num + 1)) {
                current_num += 1;
                long += 1;
            }

            longest = longest.max(long);
        }
    }
    longest
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn longest_consecutive_test() {
        struct TestCase {
            name: &'static str,
            input: Vec<i32>,
            want: i32,
        }

        let cases: Vec<TestCase> = vec![
            TestCase {name: "case1", input: vec![100, 4, 200, 1, 3, 2], want: 4},
            TestCase {name: "case2", input: vec![0, 3, 7, 2, 5, 8, 4, 6, 0, 1], want: 9},
            TestCase {name: "case3", input: vec![1, 0, 1, 2], want: 3},
        ];

        for tc in cases{
            println!("{:?}", tc.name);
            let result = longest_consecutive(tc.input);
            assert_eq!(result, tc.want);
        }
    }
}