// https://leetcode.com/problems/minimum-deletions-for-at-most-k-distinct-characters

struct Solution;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freq = s
            .into_bytes()
            .into_iter()
            .map(|b| (b - b'a') as usize)
            .fold([0; 26], |mut v, c| {
                v[c] += 1;
                v
            })
            .into_iter()
            .filter_map(|c| (c > 0).then_some(c))
            .collect::<Vec<_>>();

        freq.sort_unstable();
        freq.reverse();

        freq.into_iter().skip(k as usize).sum::<i32>()
    }
}
