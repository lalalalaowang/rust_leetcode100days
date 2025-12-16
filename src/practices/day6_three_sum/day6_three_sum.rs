use std::collections::HashSet;

pub fn three_sum(mut nums: Vec<i32>) -> Vec<Vec<i32>> {
    let n = nums.len();
    nums.sort_unstable();

    let mut result = HashSet::new();
    for i in 0..n {
        if i > 0 && nums[i] == nums[i - 1] {
            continue;
        }
        let want = -nums[i];
        let mut left = i + 1;
        let mut right = n - 1;

        while left < right {
            if nums[left] + nums[right] == want {
                result.insert(vec![nums[left], nums[right], nums[i]]);
                left += 1;
                right -= 1;
            } else if nums[left] + nums[right] > want {
                right -= 1;
            } else {
                left += 1;
            }
        }
    }
    result.into_iter().collect()
}