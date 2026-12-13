// https://leetcode.com/problems/replace-all-digits-with-characters

struct Solution;

impl Solution {
    pub fn replace_digits(s: String) -> String {
        s.into_bytes()
            .chunks(2)
            .map(|c| {
                if c.len() > 1 {
                    vec![c[0], c[0] + c[1] - b'0']
                } else {
                    vec![c[0]]
                }
            })
            .flatten()
            .map(char::from)
            .collect()
    }
}
