// https://leetcode.com/problems/process-restricted-friend-requests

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
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        use std::collections::HashSet;

        let n = n as usize;
        let restrictions = restrictions
            .into_iter()
            .map(|restriction| {
                let p1 = restriction[0] as usize;
                let p2 = restriction[1] as usize;

                (p1, p2)
            })
            .collect::<Vec<_>>();

        requests
            .into_iter()
            .scan(cm::DSU::new(n), |dsu, request| {
                let p1 = request[0] as usize;
                let p2 = request[1] as usize;

                let g1 = dsu.find(p1);
                let g2 = dsu.find(p2);

                let cannot = restrictions.iter().any(|restriction| {
                    let rg1 = dsu.find(restriction.0);
                    let rg2 = dsu.find(restriction.1);

                    (g1 == rg1 && g2 == rg2) || (g2 == rg1 && g1 == rg2)
                });

                if !cannot {
                    dsu.union(g1, g2);
                }

                Some(!cannot)
            })
            .collect()
    }
}
