// https://leetcode.com/problems/toggle-light-bulbs

struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        const M: usize = 100;

        let mut lights = [0; M + 1];
        for b in bulbs {
            lights[b as usize] ^= 1;
        }

        lights
            .into_iter()
            .enumerate()
            .filter_map(|(i, l)| (l == 1).then_some(i as i32))
            .collect()
    }
}
