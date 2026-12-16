// https://leetcode.com/problems/longest-non-decreasing-subarray-after-replacing-at-most-one-element

struct Solution;

impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        let mut to_left = vec![1; n];
        for i in 1..n {
            if nums[i - 1] <= nums[i] {
                to_left[i] = to_left[i - 1] + 1;
            }
        }

        let mut to_right = vec![1; n];
        for i in (0..n - 1).rev() {
            if nums[i + 1] >= nums[i] {
                to_right[i] = to_right[i + 1] + 1;
            }
        }

        let mut ans = if n > 1 { 2 } else { 1 };
        for i in 0..n {
            if i > 0 && i + 1 < n && nums[i - 1] <= nums[i + 1] {
                ans = ans.max(to_left[i - 1] + to_right[i + 1] + 1);
            }
            if i > 0 {
                ans = ans.max(to_left[i - 1] + 1);
            }
            if i + 1 < n {
                ans = ans.max(1 + to_right[i + 1]);
            }
        }

        ans
    }
}
