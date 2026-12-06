use std::collections::HashSet;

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
            Self::Append(x) => Self::append(value, *x),
            Self::Multiply(x) => Self::mul(value, *x),
            Self::Divide(x) => Self::div(value, *x),
            Self::Replace(x, y) => Self::replace(value, *x, y),
            Self::Oct => Self::oct(value),
            Self::BackSpace => Self::backspace(value),
        }
    }
}

pub fn run(input: &str) -> i64 {
    let mut possible_actions = Vec::new();
    for button in input.split(' ') {
        let button = &button[1..button.len() - 1];
        let act = match button.chars().next().unwrap() {
            '*' => Action::Multiply(button[1..].parse().unwrap()),
            '/' => Action::Divide(button[1..].parse().unwrap()),
            'o' => Action::Oct,
            'b' => Action::BackSpace,
            _ if button.len() == 1 => Action::Append(button.parse().unwrap()),
            _ => Action::Replace(button.chars().next().unwrap(), &button[3..]),
        };
        possible_actions.push(act);
        println!("{possible_actions:?}");
    }
    let mut results: HashSet<i64> = HashSet::from_iter([0]);
    // let possible_starts = possible_actions
    //     .iter()
    //     .filter(|a| match a {
    //         Append(_) => true,
    //         Replace(l, _) if *l == '0' => true,
    //         _ => false,
    //     })
    //     .cloned();

    let mut seen = [false; 10_000];
    seen[0] = true;
    let mut to_try: Vec<String> = vec!["0".to_owned()];
    while let Some(trying) = to_try.pop() {
        for act in &possible_actions {
            let mut s = trying.clone();
            act.apply(&mut s);
            let v = s.parse::<usize>().unwrap();
            if v <= 9999 && !seen[v] {
                seen[v] = true;
                to_try.push(s);
            }
        }
    }
    seen.into_iter()
        .enumerate()
        .fold(0, |acc, (i, v)| if v { acc + i } else { acc }) as i64
}
