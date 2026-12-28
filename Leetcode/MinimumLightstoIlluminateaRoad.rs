// https://leetcode.com/problems/minimum-lights-to-illuminate-a-road

struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();

        let mut lights = lights
            .into_iter()
            .enumerate()
            .filter_map(|(i, v)| (v > 0).then_some((i as i32 - v, i as i32 + v)))
            .collect::<Vec<_>>();

        lights.sort_unstable();

        let m = lights.len();

        let mut cur = 0;
        let mut ans = 0;
        for i in 0..m {
            while cur < lights[i].0 {
                cur += 3;
                ans += 1;
            }
            cur = cur.max(lights[i].1 + 1);
        }

        while cur < n as i32 {
            cur += 3;
            ans += 1;
        }

        ans
    }
}
