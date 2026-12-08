// https://leetcode.com/problems/minimum-average-difference

struct Solution;

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let nums = nums.into_iter().map(i64::from).collect::<Vec<_>>();
        let n = nums.len() as i64;

        let tail_sum = nums.iter().sum::<i64>();
        let tail_n = n;

        nums.into_iter()
            .enumerate()
            .fold(
                (0, 0, tail_sum, tail_n, (u64::MAX, 0)),
                |(head_sum, head_n, tail_sum, tail_n, (best_diff, best_i)), (i, num)| {
                    let head_sum = head_sum + num;
                    let head_n = head_n + 1;
                    let tail_sum = tail_sum - num;
                    let tail_n = tail_n - 1;

                    let head_avg = head_sum / head_n;
                    let tail_avg = tail_sum / tail_n.max(1);

                    let diff = tail_avg.abs_diff(head_avg);

                    let best = if diff < best_diff {
                        (diff, i)
                    } else {
                        (best_diff, best_i)
                    };

                    (head_sum, head_n, tail_sum, tail_n, best)
                },
            )
            .4
             .1 as i32
    }
}
