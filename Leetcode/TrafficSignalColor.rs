// https://leetcode.com/problems/traffic-signal-color

struct Solution;

impl Solution {
    pub fn traffic_signal(timer: i32) -> String {
        match timer {
            0 => "Green",
            30 => "Orange",
            31..=90 => "Red",
            _ => "Invalid",
        }
        .to_string()
    }
}
