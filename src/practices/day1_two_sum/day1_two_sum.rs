use std::collections::HashMap;

pub fn two_sum(vec: Vec<i32>, target: i32) -> Vec<i32> {
    let mut map = HashMap::new();
    for (i, &num) in vec.iter().enumerate() {
        let result = target - num;
        if let Some(&j) = map.get(&result) {
            return vec![j as i32, i as i32];
        }
        map.insert(num, i as i32);
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_sum_test() {

        struct TestCase {
            name: &'static str,
            nums: Vec<i32>,
            target: i32,
            want: Vec<i32>,
        }

        let test_cases = vec![
            TestCase {
                name:   "Case 1",
			    nums:   vec!{2, 7, 11, 15},
			    target: 9,
			    want:   vec!{0, 1},
            },
            TestCase {
                name:   "Case 2 - Not Found",
                nums:   vec!{1, 2, 3},
                target: 7,
                want:   vec![],
            }
        ];

        for tc in test_cases {
            println!("{}", tc.name);
            let result = two_sum(tc.nums, tc.target);
            assert_eq!(result, tc.want);
        }
    }
}

