use std::collections::HashSet;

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
    // println!("{from_to_map:?}");
    let mut next_to_check = Vec::with_capacity(8);
    let mut seen = vec![0; from_to_map.len()];
    for (from, to) in from_to_map.iter().enumerate() {
        if to.len() == 2 {
            next_to_check.push(from);
            seen[from] = 1;
        }
    }
    let mut depth = 1;
    let mut last_found = 0;
    while !next_to_check.is_empty() {
        depth += 1;
        let mut curr_to_check = next_to_check;
        next_to_check = Vec::new();
        while let Some(checking) = curr_to_check.pop() {
            for to in &from_to_map[checking] {
                if seen[*to] == 0 {
                    seen[*to] = depth;
                    next_to_check.push(*to);
                    last_found = *to;
                }
            }
        }
    }

    last_found as i64
}
