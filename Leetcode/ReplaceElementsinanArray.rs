// https://leetcode.com/problems/replace-elements-in-an-array

struct Solution;

impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        use std::collections::HashMap;

        let n = nums.len();

        let mut nums = nums
            .into_iter()
            .enumerate()
            .map(|(i, num)| (num, i))
            .collect::<HashMap<_, _>>();

        for op in operations {
            let Some(&[a, b]) = op.as_array() else {
                panic!()
            };
            let Some(p) = nums.remove(&a) else { panic!() };

            nums.insert(b, p);
        }

        nums.into_iter().fold(vec![0; n], |mut v, (a, p)| {
            v[p] = a;
            v
        })
    }
}
