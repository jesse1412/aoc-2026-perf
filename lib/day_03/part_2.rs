use std::ops::Div;

#[derive(Debug)]
struct Point {
    x: usize,
    y: usize,
}

pub fn run(input: &str) -> i64 {
    let first_line_len = input.find('\n').unwrap() - 1;
    let mut grid: Vec<Vec<bool>> = vec![vec![false; first_line_len]; first_line_len];
    let mut points = Vec::new();
    let mut x = 0;
    let mut y = 0;
    for c in input.chars() {
        match c {
            '#' => {
                grid[y][x] = true;
                points.push(Point { x, y });
                x += 1;
            }
            '\n' => {
                y += 1;
                x = 0
            }
            _ => x += 1,
        }
    }

    let mut square_count = 0;
    // Compare each point with every other point once.
    for (i, p1) in points.iter().enumerate() {
        for p2 in &points[i + 1..] {
            // Skip the \ direction, only look at / diagonals (otherwise, dupes work).
            let dx = p1.x as isize - p2.x as isize;
            let dy = p1.y as isize - p2.y as isize;
            let dy_dx = dy * dx;
            // Just the conditions where dy/dx is finite and none negative.
            if dx != 0 && dy_dx >= 0 {
                continue;
            }
            // Don't want to deal with floats, so let's scale everything up and then reject none even numbers at the end.
            let x1_mul_2 = p1.x * 2;
            let y1_mul_2 = p1.y * 2;
            let x2_mul_2 = p2.x * 2;
            let y2_mul_2 = p2.y * 2;

            let centre_x_mul_2 = x1_mul_2.midpoint(x2_mul_2);
            let centre_y_mul_2 = y1_mul_2.midpoint(y2_mul_2);
            let (centre_to_p2_mul_2_y, centre_to_p2_mul_2_x) = (
                y2_mul_2 as isize - centre_y_mul_2 as isize,
                x2_mul_2 as isize - centre_x_mul_2 as isize,
            );
            // Now just rotate that vector 90 both ways and apply as transformation to the centre.
            // So swap coords and make one negative to get our final transformation vectors.
            let transform_vec_1_x_mul_2 = -centre_to_p2_mul_2_y;
            let transform_vec_1_y_mul_2 = centre_to_p2_mul_2_x;
            let transform_vec_2_x_mul_2 = centre_to_p2_mul_2_y;
            let transform_vec_2_y_mul_2 = -centre_to_p2_mul_2_x;
            // Point of interest
            let poi_1_x_mul_2 = centre_x_mul_2 as isize + transform_vec_1_x_mul_2;
            let poi_1_y_mul_2 = centre_y_mul_2 as isize + transform_vec_1_y_mul_2;
            let poi_2_x_mul_2 = centre_x_mul_2 as isize + transform_vec_2_x_mul_2;
            let poi_2_y_mul_2 = centre_y_mul_2 as isize + transform_vec_2_y_mul_2;
            let poi_1_and_2_arr = [poi_1_x_mul_2, poi_1_y_mul_2, poi_2_x_mul_2, poi_2_y_mul_2];
            // Check if points would land wholly on o.g grid
            // Only need to check one, they're mirrored and if point is off grid in x direction, it must also be in y.
            if poi_1_x_mul_2 % 2 != 0
                // Check points are in bounds.
                || *poi_1_and_2_arr.iter().min().unwrap() < 0
                || poi_1_and_2_arr.into_iter().max().unwrap() >= (grid.len() * 2) as isize
            {
                continue;
            }
            // Now bring it back onto our actual grid:
            let p_check_1 = (poi_1_y_mul_2 / 2, poi_1_x_mul_2 / 2);
            let p_check_2 = (poi_2_y_mul_2 / 2, poi_2_x_mul_2 / 2);

            if grid[p_check_1.0 as usize][p_check_1.1 as usize]
                && grid[p_check_2.0 as usize][p_check_2.1 as usize]
            {
                square_count += 1;
            }
        }
    }
    square_count
}
