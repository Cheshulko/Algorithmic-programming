// https://leetcode.com/problems/sum-of-subarray-ranges

struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();

        let mut s = 0;
        for i in 0..n {
            let mut mi = nums[i];
            let mut ma = nums[i];
            for j in i..n {
                mi = mi.min(nums[j]);
                ma = ma.max(nums[j]);

                s += (ma - mi) as i64;
            }
        }

        s
    }
}
