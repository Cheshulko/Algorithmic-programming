// https://leetcode.com/problems/sort-items-by-groups-respecting-dependencies

mod cm_topological {
    use std::borrow::Borrow;
    use std::collections::HashMap;

    fn dfs_topological(
        cur: usize,
        edges: &HashMap<usize, Vec<usize>>,
        used: &mut HashMap<usize, bool>,
        ans: &mut Vec<usize>,
    ) {
        used.insert(cur, true);
        if let Some(edges_cur) = edges.get(&cur) {
            for &to in edges_cur {
                if !*used.entry(to).or_insert(false) {
                    dfs_topological(to, edges, used, ans);
                }
            }
        }
        ans.push(cur);
    }

    pub fn topological_sort<I>(indexs: I, edges: &HashMap<usize, Vec<usize>>) -> Vec<usize>
    where
        I: IntoIterator,
        I::Item: Borrow<usize>,
    {
        let mut ans: Vec<usize> = vec![];
        let mut used = HashMap::new();

        for to in indexs {
            let to = *to.borrow();
            if !*used.entry(to).or_insert(false) {
                dfs_topological(to, edges, &mut used, &mut ans);
            }
        }
        ans.reverse();

        ans
    }

    pub fn check_is_topological<'a>(edges: &Vec<Vec<usize>>, order: &Vec<usize>) -> bool {
        let n = edges.len();
        let mut pos = vec![0; n];
        for i in 0..n {
            pos[order[i]] = i;
        }

        for i in 0..n {
            for &to in edges[i].iter() {
                if pos[i] > pos[to] {
                    return false;
                }
            }
        }

        return true;
    }
}

use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn sort_items(
        n: i32,
        m: i32,
        mut group: Vec<i32>,
        before_items: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let (n, mut m) = (n as usize, m as usize);

        for group in group.iter_mut() {
            if *group != -1 {
                continue;
            }

            *group = m as i32;
            m += 1;
        }

        let mut group_list = vec![vec![]; m];
        for (i, &group) in group.iter().enumerate() {
            group_list[group as usize].push(i);
        }

        let mut adj_groups: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut adj_in_group: HashMap<usize, HashMap<usize, Vec<usize>>> = HashMap::new();
        let mut adj_all = vec![vec![]; n];

        for (i, before_item) in before_items.into_iter().enumerate() {
            let gi = group[i] as usize;

            for j in before_item {
                let j = j as usize;
                adj_all[j].push(i);

                let gj = group[j] as usize;
                if gi != gj {
                    adj_groups.entry(gj).or_default().push(gi);
                } else {
                    adj_in_group
                        .entry(gi)
                        .or_insert(HashMap::new())
                        .entry(j)
                        .or_insert(vec![])
                        .push(i);
                }
            }
        }

        let order_groups = cm_topological::topological_sort(0..m, &adj_groups);

        let mut ans = vec![];
        for group in order_groups {
            let order_in_group = if let Some(g) = adj_in_group.get(&group) {
                cm_topological::topological_sort(&group_list[group], g)
            } else {
                group_list[group].clone()
            };

            for i in order_in_group {
                ans.push(i);
            }
        }

        if !cm_topological::check_is_topological(&adj_all, &ans) {
            return vec![];
        }

        ans.into_iter().map(|i| i as i32).collect()
    }
}
