// https://leetcode.com/problems/longest-arithmetic-sequence-after-changing-at-most-one-element

struct Solution;

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        let mut to_left = vec![(i32::MIN, 2); n];
        to_left[0].1 = 1;
        for i in 1..n {
            let d = nums[i] - nums[i - 1];
            to_left[i].0 = d;

            if to_left[i - 1].0 == d || i - 1 == 0 {
                to_left[i].1 = to_left[i - 1].1 + 1;
            }
        }

        let mut to_right = vec![(i32::MIN, 2); n];
        to_right[n - 1].1 = 1;
        for i in (0..n - 1).rev() {
            let d = nums[i + 1] - nums[i];
            to_right[i].0 = d;

            if to_right[i + 1].0 == d || i + 1 == n - 1 {
                to_right[i].1 = to_right[i + 1].1 + 1;
            }
        }

        let mut ans = 1;
        for i in 0..n {
            if i > 0 && i + 1 < n {
                let d2 = nums[i + 1] - nums[i - 1];
                if d2.abs() % 2 != 1 {
                    ans = ans.max(3);

                    let d = d2 / 2;
                    if to_left[i - 1].0 == d && d == to_right[i + 1].0 {
                        ans = ans.max(to_left[i - 1].1 + 1 + to_right[i + 1].1);
                    }
                    if to_left[i - 1].0 == d {
                        ans = ans.max(to_left[i - 1].1 + 1 + 1);
                    }
                    if d == to_right[i + 1].0 {
                        ans = ans.max(1 + 1 + to_right[i + 1].1);
                    }
                }
            }
            if i > 0 {
                ans = ans.max(to_left[i - 1].1 + 1);
            }
            if i + 1 < n {
                ans = ans.max(1 + to_right[i + 1].1);
            }
        }

        ans
    }
}
