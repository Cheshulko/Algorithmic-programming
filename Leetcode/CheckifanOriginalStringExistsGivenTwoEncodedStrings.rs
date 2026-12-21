// https://leetcode.com/problems/check-if-an-original-string-exists-given-two-encoded-strings

struct Solution;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        use std::collections::HashMap;

        let s1 = s1.chars().collect::<Vec<_>>();
        let s2 = s2.chars().collect::<Vec<_>>();

        #[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
        enum Token {
            Char(char),
            Number(usize),
        }

        fn parse_next_tokens<'a>(s1: &'a [char]) -> Vec<(Token, &'a [char])> {
            if s1.is_empty() {
                return vec![];
            }

            let mut result = vec![];
            if s1[0].is_digit(10) {
                let mut num = 0;

                for i in 0..3.min(s1.len()) {
                    if s1[i].is_digit(10) {
                        num = num * 10 + (s1[i] as u8 - b'0') as usize;
                        result.push((Token::Number(num), &s1[i + 1..]));
                    } else {
                        break;
                    }
                }

                return result;
            } else {
                return vec![(Token::Char(s1[0]), &s1[1..])];
            }
        }

        fn match_tokens(token_1: Token, token_2: Token) -> Option<(Option<Token>, Option<Token>)> {
            match (token_1, token_2) {
                (Token::Char(ch1), Token::Char(ch2)) => {
                    if ch1 == ch2 {
                        Some((None, None))
                    } else {
                        None
                    }
                }
                (Token::Char(_), Token::Number(n2)) => {
                    if n2 > 1 {
                        Some((None, Some(Token::Number(n2 - 1))))
                    } else {
                        Some((None, None))
                    }
                }
                (Token::Number(n1), Token::Char(_)) => {
                    if n1 > 1 {
                        Some((Some(Token::Number(n1 - 1)), None))
                    } else {
                        Some((None, None))
                    }
                }
                (Token::Number(n1), Token::Number(n2)) => {
                    let consume = n1.min(n2);
                    let left_1 = n1 - consume;
                    let left_2 = n2 - consume;

                    Some((
                        if left_1 == 0 {
                            None
                        } else {
                            Some(Token::Number(left_1))
                        },
                        if left_2 == 0 {
                            None
                        } else {
                            Some(Token::Number(left_2))
                        },
                    ))
                }
            }
        }

        fn solve(
            active_1: Option<Token>,
            s1: &[char],
            active_2: Option<Token>,
            s2: &[char],
            dp: &mut HashMap<(Option<Token>, Option<Token>, usize, usize), bool>,
        ) -> bool {
            if let Some(&result) = dp.get(&(active_1, active_2, s1.len(), s2.len())) {
                return result;
            }

            if active_1.is_none() && active_2.is_none() {
                if s1.is_empty() && s2.is_empty() {
                    return true;
                }
            }

            let result = match (active_1, active_2) {
                (None, None) => {
                    let mut result = false;
                    for (token_1, rest_1) in parse_next_tokens(&s1) {
                        for (token_2, rest_2) in parse_next_tokens(&s2) {
                            if let Some((next_token_1, next_token_2)) =
                                match_tokens(token_1, token_2)
                            {
                                result =
                                    result || solve(next_token_1, rest_1, next_token_2, rest_2, dp);
                            }
                        }
                    }

                    result
                }
                (None, Some(token_2)) => {
                    let mut result = false;

                    for (token_1, rest_1) in parse_next_tokens(&s1) {
                        if let Some((next_token_1, next_token_2)) = match_tokens(token_1, token_2) {
                            result = result || solve(next_token_1, rest_1, next_token_2, s2, dp);
                        }
                    }

                    result
                }
                (Some(token_1), None) => {
                    let mut result = false;

                    for (token_2, rest_2) in parse_next_tokens(&s2) {
                        if let Some((next_token_1, next_token_2)) = match_tokens(token_1, token_2) {
                            result = result || solve(next_token_1, s1, next_token_2, rest_2, dp);
                        }
                    }

                    result
                }
                (Some(token_1), Some(token_2)) => {
                    if let Some((next_token_1, next_token_2)) = match_tokens(token_1, token_2) {
                        solve(next_token_1, s1, next_token_2, s2, dp)
                    } else {
                        false
                    }
                }
            };

            dp.insert((active_1, active_2, s1.len(), s2.len()), result);

            return result;
        }

        let mut memo: HashMap<(Option<Token>, Option<Token>, usize, usize), bool> = HashMap::new();
        solve(None, &s1, None, &s2, &mut memo)
    }
}
