// https://leetcode.com/problems/total-appeal-of-a-string

struct Solution;

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        const A: usize = 26;

        let s = s.bytes().map(|b| (b - b'a') as usize).collect::<Vec<_>>();
        let n = s.len();

        let mut freq = s.iter().enumerate().fold(
            std::array::from_fn::<_, A, _>(|_| vec![]),
            |mut v, (i, &c)| {
                v[c].push(i);
                v
            },
        );

        for f in freq.iter_mut() {
            f.reverse();
        }

        let mut ans = 0;
        for (i, c1) in s.into_iter().enumerate() {
            let mut j = i;
            let mut cnt = 1;
            let mut seen = [false; A];
            seen[c1] = true;

            loop {
                let mut next = n;
                let mut next_c = A;
                for c in 0..A {
                    while let Some(&last) = freq[c].last()
                        && last <= i
                    {
                        freq[c].pop();
                    }

                    if seen[c] {
                        continue;
                    }

                    if let Some(&last) = freq[c].last()
                        && last < next
                    {
                        next = last;
                        next_c = c;
                    }
                }

                if next == n {
                    let add = (next - j) * cnt;
                    ans += add;

                    break;
                } else {
                    // c1 ...... X ..... Y ...
                    assert!(!seen[next_c]);
                    seen[next_c] = true;

                    let add = (next - j) * cnt;
                    ans += add;
                    j = next;
                    cnt += 1;
                }
            }
        }

        ans as i64
    }
}