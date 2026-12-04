pub fn run(input: &str) -> i64 {
    let input = input.replace("\r\n", "");
    let mut res = 0;
    let mut window;
    'b: for window_length in 1..=input.len() {
        window = vec![None; input.len()];
        for (i, c) in input.chars().enumerate() {
            if c == '?' {
                continue;
            }
            if let Some(window_char) = window.get_mut(i % window_length) {
                match window_char {
                    Some(window_char) => {
                        if *window_char != c {
                            continue 'b;
                        }
                    }
                    None => *window_char = Some(c),
                }
            }
        }
        res += window_length;
        break;
    }
    res as i64
}
