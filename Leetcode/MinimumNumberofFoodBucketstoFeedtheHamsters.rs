// https://leetcode.com/problems/minimum-number-of-food-buckets-to-feed-the-hamsters

struct Solution;

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let mut hamsters = hamsters.chars().collect::<Vec<_>>();
        let n = hamsters.len();

        let mut ans = 0;
        for i in 0..n {
            if hamsters[i] != 'H' {
                continue;
            }

            let mut have = false;
            if i > 0 && hamsters[i - 1] == 'F' {
                have = true;
            }
            if i + 1 < n && hamsters[i + 1] == 'F' {
                have = true;
            }

            if !have {
                ans += 1;
                if i + 1 < n && hamsters[i + 1] == '.' {
                    hamsters[i + 1] = 'F';
                } else if i > 0 && hamsters[i - 1] == '.' {
                    hamsters[i - 1] = 'F';
                } else {
                    return -1;
                }
            }
        }

        ans
    }
}
