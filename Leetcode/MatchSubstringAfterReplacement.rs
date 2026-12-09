// https://leetcode.com/problems/match-substring-after-replacement

struct Solution;

impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let s = s
            .into_bytes()
            .into_iter()
            .map(|b| (b - b'0') as usize)
            .collect::<Vec<_>>();
        let sub = sub
            .into_bytes()
            .into_iter()
            .map(|b| (b - b'0') as usize)
            .collect::<Vec<_>>();

        const A: usize = 100;
        let mut can = mappings
            .into_iter()
            .fold(vec![vec![0; A]; A], |mut can, m| {
                let a = (m[0] as u8 - b'0') as usize;
                let b = (m[1] as u8 - b'0') as usize;

                can[b][a] = 1;
                can
            });

        for i in 0..A {
            can[i][i] = 1;
        }

        let (n, m) = (s.len(), sub.len());
        for i in 0..n + 1 - m {
            let mut cnt = 0;
            for j in 0..m {
                cnt += can[s[i + j]][sub[j]];
            }
            if cnt == m {
                return true;
            }
        }

        false
    }
}
