use std::collections::{HashMap, HashSet};

pub fn run(input: &str) -> i64 {
    let mut from_to_map: Vec<HashSet<usize>> = Vec::new();
    for line in input.lines() {
        if let Some((from, tos)) = line.split_once('-') {
            let from = from.parse::<usize>().unwrap();
            for to in tos.split(',') {
                let to = to.parse::<usize>().unwrap();
                let needed = (from.max(to) + 1).saturating_sub(from_to_map.len());
                for _ in 0..needed {
                    from_to_map.push(HashSet::new());
                }
                from_to_map[from].insert(to);
                from_to_map[to].insert(from);
            }
        } else {
            unreachable!()
        }
    }
    // println!("FT {from_to_map:?}");
    let mut corners = Vec::with_capacity(4);
    for (from, to) in from_to_map.iter().enumerate() {
        if to.len() == 2 {
            corners.push(from);
            if corners.len() == 4 {
                break;
            }
        }
    }

    // println!("COR {corners:?}");
    // If we BFS from two "adjacent" corners and record distances from them, we can find co-ordinates.
    // So... First step is to figure out which corners are adjacent.
    // Simple, BFS from one corner until there's only 1 remaining, that must be opposite.
    // Then we can just take one of the other two corners.
    // While we're there, we can record distances from our initial corner in the first pass.
    const IMPORTANT_IDS: [usize; 4] = [1, 2, 3, 2026];
    let mut important_id_distances_1 = HashMap::with_capacity(4);
    let mut depth = 0;
    let mut last_found = 0;
    let mut next_to_check = vec![corners.pop().unwrap()];
    if IMPORTANT_IDS.contains(next_to_check.last().unwrap()) {
        important_id_distances_1.insert(*next_to_check.last().unwrap(), 0);
    }
    let mut seen = vec![false; from_to_map.len()];
    seen[*next_to_check.last().unwrap()] = true;
    while !next_to_check.is_empty() {
        depth += 1;
        let mut curr_to_check = next_to_check;
        next_to_check = Vec::new();
        while let Some(checking) = curr_to_check.pop() {
            for to in &from_to_map[checking] {
                if !seen[*to] {
                    seen[*to] = true;
                    next_to_check.push(*to);
                    last_found = *to;
                    if IMPORTANT_IDS.contains(to) {
                        important_id_distances_1.insert(*to, depth);
                    }
                }
            }
        }
    }

    // Now we know the opposite corner id (last_found).
    // We arbitrarily pick one of the OTHER corners.
    let adjacent_corner = corners.into_iter().find(|x| *x != last_found).unwrap();
    // BFS and take the important distances from that corner:
    let mut important_id_distances_2 = HashMap::with_capacity(4);
    let mut depth = 0;
    let mut next_to_check = vec![adjacent_corner];
    if IMPORTANT_IDS.contains(next_to_check.last().unwrap()) {
        important_id_distances_2.insert(*next_to_check.last().unwrap(), 0);
    }
    let mut seen = vec![false; from_to_map.len()];
    seen[*next_to_check.last().unwrap()] = true;
    'outer: while !next_to_check.is_empty() {
        depth += 1;
        let mut curr_to_check = next_to_check;
        next_to_check = Vec::new();
        while let Some(checking) = curr_to_check.pop() {
            for to in &from_to_map[checking] {
                if !seen[*to] {
                    seen[*to] = true;
                    next_to_check.push(*to);
                    if IMPORTANT_IDS.contains(to) {
                        important_id_distances_2.insert(*to, depth);
                        if important_id_distances_2.len() == 4 {
                            break 'outer;
                        }
                    }
                }
            }
        }
    }

    // Now we can use distances to bilocate(?) each important ID.
    // Formulas of "distance" lines are (imagine / and \ diagonals starting in adjacent grid corners):
    // y = -x + distance1
    // y =  x + distance2 + 1 - grid_width
    // So I think we can just numerically solve this... In theory.......
    // So one more side quest, calculate grid size to get offsets...
    // Grid size expands outwards. 1, 9, 25...
    // That's area = (2n-1)^2 (sides grow by 2 each n, then sq for a square).
    // We know area, so rearrange = ((area ^ 0.5) + 1) / 2
    let n = ((from_to_map.len().isqrt()) + 1) / 2;
    // And width is 2(n-1) + 1, which gives us our offsets.
    let grid_width = 2 * n - 1;

    let mut important_id_to_initial_coords = HashMap::with_capacity(4);
    // println!("DIS {important_id_distances_1:?}");
    for (important_id, important_id_dist_1) in important_id_distances_1 {
        let important_id_dist_2 = important_id_distances_2.get(&important_id).unwrap();
        // Let's start from top left of the grid (I visualize coords upside down).
        // y = -x + distance1
        // And top right
        // y = x + distance2 + 1 - grid width
        // Make them equal and solve:
        // x + distance2 + 1 - grid width = -x + distance1
        // x = ((distance1 + grid width - 1) - distance2) / 2
        // Now we just solve:
        let x = ((important_id_dist_1 + grid_width - 1) - important_id_dist_2) / 2;
        let y = important_id_dist_1 - x;
        important_id_to_initial_coords.insert(important_id, (x, y));
    }

    // Okay finishing up. We need to find the transformations that will map:
    // 1 -> 47, 30
    // 2 -> 29, 59
    // 3 -> 56, 35
    // We know their positions on a 0 co-ordinate system at maybe the wrong flip/rotation.
    // So we could probably math this out too...
    // Flips/rotates/translations can be modelled as matrices.
    // I don't remember how that shit works lol I'm cooked.
    // Let's just try every orientation + every flipped orientation and find the fitting translation.
    let mut important_id_to_initial_coords_orientations: Vec<HashMap<usize, (usize, usize)>> =
        Vec::with_capacity(8);
    // println!("INIT {important_id_to_initial_coords:?}");
    for i in 1..=4 {
        important_id_to_initial_coords_orientations.push(
            important_id_to_initial_coords
                .iter()
                .map(|(id, v)| (*id, v.rotate_90(grid_width, i)))
                .collect(),
        );
        important_id_to_initial_coords_orientations.push(
            important_id_to_initial_coords
                .iter()
                .map(|(id, v)| (*id, v.flip(grid_width).rotate_90(grid_width, i)))
                .collect(),
        );
    }

    // println!("ORI {important_id_to_initial_coords_orientations:?}");

    let given_targeted_positions: HashMap<usize, (isize, isize)> =
        HashMap::from_iter([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    // HashMap::from_iter([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);

    'outer: for orient in important_id_to_initial_coords_orientations {
        // println!("CURR ORI {orient:?}");
        // Now we just find the appropriate simple translation that aligns.
        let arbitrary_special_point = orient[&1];
        let (translation_x, translation_y) = (
            47 - arbitrary_special_point.0 as isize,
            30 - arbitrary_special_point.1 as isize,
        );
        // Then check all the other points align. First match = victory.
        for (id, (x, y)) in &orient {
            if *id == 2026 {
                continue;
            }
            let (target_x, target_y) = given_targeted_positions[id];
            if *x as isize + translation_x != target_x || *y as isize + translation_y != target_y {
                continue 'outer;
            }
        }
        let result_pre_transform = orient[&2026];
        let result = (
            result_pre_transform.0 as isize + translation_x,
            result_pre_transform.1 as isize + translation_y,
        );
        println!("RES {result:?}");
        return 0;
    }
    unreachable!();
}

trait Transform {
    fn rotate_90(self, grid_width: usize, times: usize) -> (usize, usize);
    fn flip(self, grid_width: usize) -> (usize, usize);
}

impl Transform for (usize, usize) {
    fn rotate_90(self, grid_width: usize, times: usize) -> (usize, usize) {
        let mut v = self;
        for _ in 0..times {
            v = (v.1, (grid_width - 1) - v.0)
        }
        v
    }

    fn flip(self, grid_width: usize) -> (usize, usize) {
        (grid_width - 1 - self.0, self.1)
    }
}
