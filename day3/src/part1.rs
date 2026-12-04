pub fn part1() {
    let input = include_str!("input.txt");
    let input = input.split("\n").collect::<Vec<_>>();
    let input = input
        .iter()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    println!("{:?}", input);
    let mut trees: Vec<(i32, i32)> = Vec::new();
    let mut num = 0;
    for (y, row) in input.iter().enumerate() {
        for (x, &land) in row.iter().enumerate() {
            let current = (x as i32, y as i32);
            println!("land: {land}");
            if land == '#' {
                for tree in &trees {
                    let length = current.0 - tree.0;
                    if (length + current.1) as usize >= input.len() {
                        continue;
                    }
                    println!("testing a length of {length}");
                    if input[(current.1 + length) as usize][tree.0 as usize] == '#'
                        && input[(current.1 + length) as usize][current.0 as usize] == '#'
                    {
                        num += 1;
                    }
                }
                trees.push(current)
            }
        }
        trees.clear();
    }
    println!("{num}")
}
