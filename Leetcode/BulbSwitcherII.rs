// https://leetcode.com/problems/bulb-switcher-ii

struct Solution;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let (n, p) = (n as usize, presses as usize);

        let mut seen = [false; 1 << 6];
        for mask in 0..(1 << 4) {
            let b1 = ((mask & (1 << 0)) > 0) as usize;
            let b2 = ((mask & (1 << 1)) > 0) as usize;
            let b3 = ((mask & (1 << 2)) > 0) as usize;
            let b4 = ((mask & (1 << 3)) > 0) as usize;

            let s = b1 + b2 + b3 + b4;
            if p < s || (p - s) % 2 == 1 {
                continue;
            }

            let mut state = 0;
            for i in 0..=5.min(n - 1) {
                if b1 == 1 {
                    state ^= 1 << i;
                }
                if b2 == 1 && i % 2 == 0 {
                    state ^= 1 << i;
                }
                if b3 == 1 && i % 2 == 1 {
                    state ^= 1 << i;
                }
                if b4 == 1 && i % 3 == 0 {
                    state ^= 1 << i;
                }
            }

            seen[state] = true;
        }

        seen.into_iter().filter(|&x| x).count() as i32
    }
}
