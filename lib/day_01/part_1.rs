#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
struct Top {
    count: u16,
    value: usize,
}

pub fn run(input: &str) -> i64 {
    let mut counts = [0; 1000];
    let mut tops = [Top { value: 0, count: 0 }; 3];
    let mut lowest_in_top_count = 0;
    for line in input.lines() {
        let v: usize = line.parse().unwrap();
        counts[v] += 1;
        if let Some(top) = tops.iter_mut().find(|t| t.value == v) {
            top.count = counts[v];
        } else if counts[v] == lowest_in_top_count + 1 {
            let top = tops
                .iter_mut()
                .find(|t| t.value != v && t.count < counts[v])
                .unwrap();
            top.value = v;
            top.count = counts[v];
        };

        lowest_in_top_count = tops.iter().min().unwrap().count;
    }
    tops.into_iter().fold(1, |acc, top| acc * top.value) as i64
}
