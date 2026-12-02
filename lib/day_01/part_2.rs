use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct ValWithCount {
    count: usize,
    value: u16,
}

pub fn run(input: &str) -> i64 {
    let mut counts: Vec<ValWithCount> = (0..1000)
        .map(|i| ValWithCount { value: i, count: 0 })
        .collect();
    counts[0].count = usize::MAX;
    for line in input.lines() {
        let v: usize = line.parse().unwrap();
        counts[v].count += 1;
    }
    let mut heap = BinaryHeap::new();
    let mut counts_iter = counts.into_iter().filter(|c| c.count > 0);
    heap.push(counts_iter.next().unwrap());
    heap.push(counts_iter.next().unwrap());
    heap.push(counts_iter.next().unwrap());
    for count in counts_iter {
        if count.count < heap.peek().unwrap().count {
            heap.pop();
            heap.push(count);
        }
    }
    heap.into_iter()
        .map(|count| count.value as i64)
        .product::<i64>()
}
