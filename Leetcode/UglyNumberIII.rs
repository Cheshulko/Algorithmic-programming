// https://leetcode.com/problems/ugly-number-iii

struct Solution;

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        pub fn gcd(a: i64, b: i64) -> i64 {
            use std::mem::swap;

            let mut a = a.abs();
            let mut b = b.abs();

            if a == 0 {
                return b;
            }
            if b == 0 {
                return a;
            }

            while a != 0 {
                if a < b {
                    swap(&mut a, &mut b);
                }
                a %= b;
            }
            b
        }

        pub fn lcm(a: i64, b: i64) -> i64 {
            a / gcd(a, b) * b
        }

        fn calc(n: i64, a: i64, b: i64, c: i64) -> i64 {
            let da = n / a;
            let db = n / b;
            let dc = n / c;
            let dab = n / lcm(a, b);
            let dbc = n / lcm(b, c);
            let dac = n / lcm(a, c);
            let dabc = n / lcm(lcm(a, b), c);

            da + db + dc - dab - dbc - dac + dabc
        }

        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
        let mut l = 0;
        let mut r = i32::MAX as i64;
        while r - l > 1 {
            let m = (r + l) / 2;
            if calc(m, a, b, c) < n {
                l = m;
            } else {
                r = m;
            }
        }

        r as i32
    }
}
