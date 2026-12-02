use std::collections::HashMap;

pub fn part1() {
    let input = include_str!("input.txt");
    let input_list: Vec<&str> = input.split("\n").collect();
    let mut count = HashMap::new();
    for num in input_list {
        let num = num.parse::<i32>().unwrap();
        count
            .entry(num)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted = count.iter().collect::<Vec<_>>();
    sorted.sort_by(|(_, left), (_, right)| left.cmp(right));
    let fin = sorted[0].0 * sorted[1].0 * sorted[2].0;
    println!("{fin}");
}
