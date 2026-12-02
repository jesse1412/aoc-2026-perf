pub fn run(input: &str) -> i64 {
    let mut prev_pos = 0;
    let mut tot = 0;
    for c in input.chars() {
        let pos: i32 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };
        let signed_diff = pos - prev_pos;
        let moved = if signed_diff <= 0 {
            6 + signed_diff
        } else {
            signed_diff
        };
        tot += moved;
        prev_pos = pos;
    }
    tot as i64
}
