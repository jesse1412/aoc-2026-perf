pub fn run(input: &str) -> i64 {
    let mut counts = [0_u32; 6];
    for c in input.chars() {
        let pos: usize = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };
        counts[pos] += 1;
    }

    let mut tot = 0;
    for c in counts {
        tot += (c.saturating_sub(1)) * 6;
    }
    // First have to "hop" to red, then next most efficient is 1 left of red, and so on.
    let hop_order = [0, 5, 4, 3, 2, 1];
    let mut at = 0;
    for ho in hop_order {
        if counts[ho] > 0 {
            let signed_diff = ho as i32 - at as i32;
            let moved = if signed_diff <= 0 {
                6 + signed_diff
            } else {
                signed_diff
            };
            tot += moved as u32;
            at = ho as u32;
        }
    }
    tot as i64
}
