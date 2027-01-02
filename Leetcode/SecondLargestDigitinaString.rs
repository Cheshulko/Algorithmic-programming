// https://leetcode.com/problems/second-largest-digit-in-a-string

struct Solution;

impl Solution {
    pub fn second_highest(s: String) -> i32 {
        let mut s = s
            .chars()
            .filter(|&c| c < 'a' || c > 'z')
            .collect::<Vec<_>>();

        s.sort_unstable();
        s.dedup();

        if s.len() > 1 {
            (s[s.len() - 2] as u8 - b'0') as i32
        } else {
            -1
        }
    }
}
