// https://leetcode.com/problems/apply-discount-every-n-orders

use std::collections::HashMap;

struct Cashier {
    n: usize,
    discount: i32,
    products: Vec<i32>,
    prices: Vec<i32>,

    m: HashMap<i32, i32>,
    cnt: usize,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let m = products
            .iter()
            .zip(prices.iter())
            .map(|(x, y)| (*x, *y))
            .collect::<HashMap<_, _>>();

        Self {
            n: n as usize,
            discount,
            products,
            prices,
            m,
            cnt: 1,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut sum: f64 = 0.;
        for (p, a) in product.into_iter().zip(amount.into_iter()) {
            sum += (self.m.get(&p).copied().unwrap_or_default() * a) as f64;
        }

        if self.cnt % self.n == 0 {
            sum *= (100 - self.discount) as f64 / 100.0;
        }
        self.cnt += 1;

        sum
    }
}
