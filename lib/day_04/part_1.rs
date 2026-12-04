pub fn run(input: &str) -> i64 {
    let mut res = 0;
    let mut window;
    for line in input.lines() {
        'b: for window_length in 1..=8 {
            window = [None; 8];
            for (i, c) in line.chars().enumerate() {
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
    }
    res as i64
}
