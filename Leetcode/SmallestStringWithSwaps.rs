// https://leetcode.com/problems/smallest-string-with-swaps

mod cm {
    use std::mem::swap;

    pub struct DSU {
        parents: Vec<usize>,
        pub ranks: Vec<usize>,
    }

    impl DSU {
        pub fn new(size: usize) -> Self {
            Self {
                parents: (0..size).collect(),
                ranks: vec![1; size],
            }
        }

        pub fn find(&mut self, x: usize) -> usize {
            if x != self.parents[x] {
                self.parents[x] = self.find(self.parents[x]);
            }

            self.parents[x]
        }

        pub fn same(&mut self, mut x: usize, mut y: usize) -> bool {
            x = self.find(x);
            y = self.find(y);

            x == y
        }

        pub fn union(&mut self, mut x: usize, mut y: usize) -> bool {
            x = self.find(x);
            y = self.find(y);

            if x == y {
                return false;
            }

            if self.ranks[x] < self.ranks[y] {
                swap(&mut y, &mut x);
            }

            self.parents[y] = x;
            self.ranks[x] += self.ranks[y];

            true
        }
    }
}

struct Solution;

impl Solution {
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        let n = s.len();
        let s = s.chars().collect::<Vec<_>>();
        let mut ans = s.clone();

        let mut dsu = cm::DSU::new(n);
        for pair in pairs {
            dsu.union(pair[0] as usize, pair[1] as usize);
        }

        let mut groups = vec![vec![]; n];
        for i in 0..n {
            groups[dsu.find(i)].push(i);
        }

        for mut g in groups {
            let mut gs = g.clone();
            gs.sort_unstable_by(|&a, &b| s[a].cmp(&s[b]));

            for (i, j) in g.into_iter().zip(gs.into_iter()) {
                ans[i] = s[j];
            }
        }

        ans.into_iter().collect()
    }
}
