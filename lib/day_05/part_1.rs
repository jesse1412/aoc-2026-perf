use std::collections::HashSet;

use crate::day_05::part_1::Action::{Append, Divide, Multiply, Replace};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Action<'a> {
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace(char, &'a str),
    Oct,
    BackSpace,
}

impl<'a> Action<'a> {
    fn append(value: &mut String, c: char) {
        value.push(c);
    }

    fn mul(value: &mut String, v: u32) {
        let res: u32 = value.parse::<u32>().unwrap() * v;
        *value = res.to_string();
    }

    fn div(value: &mut String, v: u32) {
        let res: u32 = value.parse::<u32>().unwrap() / v;
        *value = res.to_string();
    }

    fn replace(value: &mut String, from: char, to: &str) {
        *value = value.replace(from, to);
    }

    fn oct(value: &mut String) {
        *value = format!("{:o}", value.parse::<u32>().unwrap());
    }

    fn backspace(value: &mut String) {
        value.pop();
        if value.is_empty() {
            value.push('0');
        }
    }

    pub fn apply(&self, value: &mut String) {
        match self {
            Append(x) => Self::append(value, *x),
            Multiply(x) => Self::mul(value, *x),
            Divide(x) => Self::div(value, *x),
            Replace(x, y) => Self::replace(value, *x, y),
            Action::Oct => Self::oct(value),
            Action::BackSpace => Self::backspace(value),
        }
    }
}

pub fn run(input: &str) -> i64 {
    let mut possible_actions = HashSet::new();
    for button in input.split(' ') {
        let button = &button[1..button.len() - 1];
        let act = match button.chars().next().unwrap() {
            '*' => Multiply(button[1..].parse().unwrap()),
            '/' => Divide(button[1..].parse().unwrap()),
            'o' => Action::Oct,
            'b' => Action::BackSpace,
            _ if button.len() == 1 => Append(button.parse().unwrap()),
            _ => Replace(button.chars().next().unwrap(), &button[3..]),
        };
        possible_actions.insert(act);
        println!("{possible_actions:?}");
    }
    let mut results: HashSet<i64> = HashSet::from_iter([0]);
    let possible_starts = possible_actions.iter().filter(|a| match a {
        Append(_) => true,
        Replace(l, _) if *l == '0' => true,
        _ => false,
    });

    let mut start_value: String;
    for start in possible_starts {
        start_value = "0".to_owned();
        start.apply(&mut start_value);
        results.insert(start_value.clone().parse().unwrap());
        for act in &possible_actions {
            let mut curr_value = start_value.clone();
            act.apply(&mut curr_value);
            results.insert(curr_value.clone().parse().unwrap());
            for act in &possible_actions {
                let mut curr_value_inner = curr_value.clone();
                act.apply(&mut curr_value_inner);
                results.insert(curr_value_inner.clone().parse().unwrap());
            }
        }
    }
    // let mut x: Vec<i64> = results.iter().map(|s| s.parse().unwrap()).collect();
    // x.sort_unstable();
    // println!("{x:?}",);
    results.into_iter().sum()
}
