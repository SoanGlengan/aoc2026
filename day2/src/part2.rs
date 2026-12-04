pub fn part2() {
    let input = include_str!("input.txt");
    let mut input = input.chars().collect::<Vec<_>>();
    let roygbv = String::from("roygbv").chars().collect::<Vec<_>>();
    let backwards = String::from("rvbgyo").chars().collect::<Vec<_>>();
    input.sort_by(|a, b| {
        backwards
            .iter()
            .position(|&x| x == *a)
            .cmp(&backwards.iter().position(|&y| y == *b))
    });
    dbg!((input.len() * 6 - 5));
    let mut moves = 0;
    let mut current = 0;
    for letter in input {
        loop {
            current += 1;
            if current > roygbv.len() - 1 {
                current = 0;
            };
            let check = roygbv[current];
            if letter == check {
                moves += 1;
                // println!("we found the letter {letter}");

                break;
            } else {
                moves += 1;
            }
        }
    }
    println!("{moves}")
}
