pub fn move_zeroes(nums: &mut Vec<i32>) {
    let mut slow = 0;

    for fast in 1..nums.len() {
        if nums[fast] != 0 {
            nums.swap(fast, slow);
            slow += 1;
        }
    }
}