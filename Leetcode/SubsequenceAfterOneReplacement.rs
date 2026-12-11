// https://leetcode.com/problems/subsequence-after-one-replacement

struct Solution;

impl Solution {
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let s = s.chars().collect::<Vec<_>>();
        let t = t.chars().collect::<Vec<_>>();
        let sn = s.len();
        let tn = t.len();

        let ts = t
            .into_iter()
            .enumerate()
            .fold(vec![vec![]; 26], |mut v, (i, c)| {
                v[(c as u8 - b'a') as usize].push(i);
                v
            });

        let mut dp = vec![[usize::MAX, usize::MAX]; sn + 1];
        dp[0][0] = 0;

        for i in 0..sn {
            let c = (s[i] as u8 - b'a') as usize;

            {
                let prev_pos_from = dp[i][0];
                if prev_pos_from < tn {
                    let pos = ts[c].partition_point(|&p| p < prev_pos_from);
                    if pos < ts[c].len() {
                        dp[i + 1][0] = dp[i + 1][0].min(ts[c][pos] + 1);
                    }

                    dp[i + 1][1] = dp[i + 1][1].min(prev_pos_from + 1);
                }
            }
            {
                let prev_pos_from = dp[i][1];
                if prev_pos_from < tn {
                    let pos = ts[c].partition_point(|&p| p < prev_pos_from);
                    if pos < ts[c].len() {
                        dp[i + 1][1] = dp[i + 1][1].min(ts[c][pos] + 1);
                    }
                }
            }
        }

        dp[sn][0] != usize::MAX || dp[sn][1] != usize::MAX
    }
}
