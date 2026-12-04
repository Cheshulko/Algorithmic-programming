// https://leetcode.com/problems/first-matching-character-from-both-ends

struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let s = s.chars().collect::<Vec<_>>();
        let n = s.len();

        if let Some(i) = (0..n).filter(|&i| s[i] == s[n - i - 1]).next() {
            i as i32
        } else {
            -1
        }
    }
}
