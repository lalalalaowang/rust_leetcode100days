pub fn max_area(height: Vec<i32>) -> i32 {
    let mut left = 0;
    let mut right = height.len() - 1;
    let mut max = 0;

    while left != right {
        max = max.max(height[left].min(height[right]) * (right - left) as i32);
        if height[left] < height[right] {
            left += 1;
        } else {
            right -= 1;
        }
    }

    max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_area() {
        struct TestCase {
            name: &'static str,
            input: Vec<i32>,
            want: i32,
        }

        let cases = vec![
            TestCase {
                name: "case1",
                input: vec![1, 8, 6, 2, 5, 4, 8, 3, 7],
                want: 49,
            },
            TestCase {
                name: "case2",
                input: vec![1, 1],
                want: 1,
            }
        ];

        for tc in cases {
            println!("{}", tc.name);
            let get = max_area(tc.input);
            assert_eq!(tc.want, get);
        }
    }
}