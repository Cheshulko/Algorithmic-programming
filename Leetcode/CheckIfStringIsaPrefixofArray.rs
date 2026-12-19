// https://leetcode.com/problems/check-if-string-is-a-prefix-of-array

struct Solution;

impl Solution {
    pub fn is_prefix_string(s: String, mut words: Vec<String>) -> bool {
        let mut s = s.as_str();
        for w in words.iter() {
            if s.starts_with(w) {
                s = &s[w.len()..];
            } else {
                return s.is_empty();
            }
        }

        return s.is_empty();
    }
}
