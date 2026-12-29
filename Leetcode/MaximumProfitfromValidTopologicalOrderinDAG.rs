// https://leetcode.com/problems/maximum-profit-from-valid-topological-order-in-dag

struct Solution;

impl Solution {
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;

        let edges = edges.into_iter().fold(vec![vec![]; n], |mut edges, e| {
            let (v, u) = (e[0] as usize, e[1] as usize);
            edges[v].push(u);
            edges
        });

        let mut out_mask = vec![0; n];
        for (i, v) in edges.iter().enumerate() {
            let mut mask = 0;
            for &j in v.iter() {
                mask |= 1 << j;
            }

            out_mask[i] = mask;
        }

        let mut dp = vec![0; 1 << n];
        for mask in 0_usize..1 << n {
            let bits_cnt = 1 + mask.count_ones() as i32;

            for to in 0..n {
                if (mask & (1 << to)) != 0 {
                    continue;
                }

                if mask & out_mask[to] != 0 {
                    continue;
                }

                dp[mask | (1 << to)] = dp[mask | (1 << to)].max(dp[mask] + bits_cnt * score[to])
            }
        }

        dp[(1 << n) - 1]
    }
}
