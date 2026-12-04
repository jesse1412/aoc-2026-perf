pub fn run(input: &str) -> i64 {
    // Shoot a beam through each diagonal
    // Compare each point on the diagonal (if other 2 corners are filled, it's a match)
    let mut grid: Vec<Vec<bool>> = vec![Vec::new()];
    for c in input.chars() {
        match c {
            '.' => grid.last_mut().unwrap().push(false),
            '#' => grid.last_mut().unwrap().push(true),
            '\n' => grid.push(Vec::new()),
            '\r' => {}
            _ => unreachable!(),
        }
    }

    let diag_count = 2 * grid.len() - 1;
    let mut y_clamps = Vec::with_capacity(grid.len());
    // First compute the bounds for our lines.
    for i in 0..diag_count {
        y_clamps.push((
            diag_count.strict_sub(grid.len()).saturating_sub(i),
            diag_count.strict_sub(grid.len().max(i + 1)),
        ));
    }
    // Now check each diagonal line.
    // Get all points on each diagonal into found_on_line
    let mut squares = 0;
    let mut found_on_line = Vec::with_capacity(diag_count);
    for (i, (y_start, y_end)) in y_clamps.iter().enumerate() {
        let offset = diag_count as isize / 2 - i as isize;
        found_on_line.clear();
        for y in *y_start..=*y_end {
            // y = x + offset.
            // x = y - offset.
            let x = 0.max(y as isize - offset) as usize;
            if grid[y][x] {
                found_on_line.push((y, x));
            }
        }
        // Now use found_on_line to check for any squares.
        for (j, (y1, x1)) in found_on_line.iter().enumerate() {
            for (y2, x2) in found_on_line[j + 1..].iter() {
                if grid[*y1][*x2] && grid[*y2][*x1] {
                    squares += 1;
                }
            }
        }
    }
    squares
}
