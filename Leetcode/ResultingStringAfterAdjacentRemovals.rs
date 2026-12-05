// https://leetcode.com/problems/resulting-string-after-adjacent-removals

struct Solution;

impl Solution {
    pub fn resulting_string(s: String) -> String {
        const M: u8 = b'z'.abs_diff(b'a');

        let mut s = s.into_bytes().into_iter().rev().collect::<Vec<_>>();
        let mut ans: Vec<u8> = vec![];

        while let Some(c) = s.pop() {
            match ans.last() {
                Some(&u) if u.abs_diff(c) == 1 || u.abs_diff(c) == M => {
                    ans.pop();
                }
                Some(_) => ans.push(c),
                None => ans.push(c),
            }
        }

        String::from_utf8(ans).unwrap()
    }
}
