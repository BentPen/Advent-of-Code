advent_of_code::solution!(1);

use std::cmp::Ordering;
use std::collections::HashMap;
use std::str::FromStr;

// #[derive(Debug)]
struct IdCount{
    id: u64,
    count: usize,
    order: usize,
}
impl PartialEq for IdCount {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}
impl Eq for IdCount {}

impl PartialOrd for IdCount {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if &self.count == &other.count {
            return Some(Ord::cmp(&self.order, &other.order));
        }
        Some(Ord::cmp(&self.count, &other.count))
    }
}
impl Ord for IdCount {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

fn count_ids(list_in: &str) -> Vec<IdCount> {
    let mut list_out: Vec<IdCount> = Vec::with_capacity(100);
    let mut order_map = HashMap::with_capacity(100);
    let mut next_order = 0;
    let mut lines = list_in.lines();
    if let Some(line) = lines.next() {
        if let Ok(line_val) = u64::from_str(line) {
            order_map.insert(line_val, next_order);
            list_out.push(IdCount{id: line_val, count: 1, order: next_order});
            next_order += 1;
        }
    } else {
        return Vec::with_capacity(0);
    }
    for line in list_in.lines() {
        let line_val = u64::from_str(line).unwrap();
        if let Some(&value) = order_map.get(&line_val) {
            list_out[value].count += 1;
            continue;
        }
        order_map.insert(line_val, next_order);
        list_out.push(IdCount{id: line_val, count: 1, order: next_order});
        next_order += 1;
    }
    list_out
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut count_list = count_ids(input);
    count_list.sort();
    count_list.reverse();
    let mut id_prod = 1;
    for (idx, item) in count_list.into_iter().enumerate() {
        id_prod *= item.id;
        if idx == 2 {
            return Some(id_prod);
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut count_list = count_ids(input);
    count_list.sort();
    let mut id_prod = 1;
    for (idx, item) in count_list.into_iter().enumerate() {
        id_prod *= item.id;
        if idx == 2 {
            return Some(id_prod);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(210));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
