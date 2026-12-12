// https://leetcode.com/problems/maximum-product-of-three-elements-after-one-replacement

struct Solution;

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        const MA: i64 = 100_000;
        const MI: i64 = -100_000;

        let n = nums.len();
        let mut nums = nums.into_iter().map(i64::from).collect::<Vec<_>>();
        nums.sort_unstable();

        let n1 = nums[0] * nums[1] * MA;
        let n2 = nums[n - 1] * nums[n - 2] * MA;
        let n3 = nums[0] * nums[n - 1] * MI;

        n1.max(n2).max(n3)
    }
}
