pub fn part2() {
    let input = include_str!("input.txt");
    let mut input = input.chars().collect::<Vec<_>>();
    let roygbv = String::from("roygbv").chars().collect::<Vec<_>>();
    println!("{:?}", input);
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
                println!("we found the letter {letter}");

                break;
            } else {
                moves += 1;
            }
        }
    }
    println!("{moves}")
}
