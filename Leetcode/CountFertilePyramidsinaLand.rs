// https://leetcode.com/problems/count-fertile-pyramids-in-a-land

struct Solution;

impl Solution {
    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let n1 = Solution::count_pyramids_inner(&grid);

        let n = grid.len();
        for i in 0..(n / 2) {
            grid.swap(i, n - 1 - i);
        }
        let n2 = Solution::count_pyramids_inner(&grid);

        n1 + n2
    }

    pub fn count_pyramids_inner(grid: &Vec<Vec<i32>>) -> i32 {
        let (n, m) = (grid.len(), grid[0].len());

        let mut to_right = vec![vec![0; m + 2]; n];
        let mut to_left = vec![vec![0; m + 2]; n];
        for i in 0..n {
            for j in 0..m {
                if grid[i][j] == 1 {
                    to_left[i][j + 1] = 1 + to_left[i][j];
                }
            }
        }
        for i in 0..n {
            for j in (0..m).rev() {
                if grid[i][j] == 1 {
                    to_right[i][j] = 1 + to_right[i][j + 1];
                }
            }
        }

        let mut ans = 0;
        for j in 0..m {
            let (mut i0, mut i1) = (0, 0);
            while i0 < n {
                while i0 < n && grid[i0][j] == 0 {
                    i0 += 1;
                }
                i1 = i1.max(i0);

                let mut d = i1 - i0;
                while i1 + 1 < n
                    && (grid[i1 + 1][j] == 1
                        && to_left[i1 + 1][j + 1] - 1 >= (d + 1)
                        && to_right[i1 + 1][j] - 1 >= (d + 1))
                {
                    i1 += 1;
                    d += 1;
                }

                if i0 < n {
                    ans += d;
                }

                i0 += 1;
            }
        }

        ans as i32
    }
}
