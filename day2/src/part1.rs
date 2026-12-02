pub fn part1() {
    let input = include_str!("input.txt");
    let input = input.chars().collect::<Vec<_>>();
    println!("{:?}", input);
    let roygbv = String::from("roygbv").chars().collect::<Vec<_>>();
    let mut moves = 0;
    let mut current = 0;
    for letter in input {
        while true {
            current += 1;
            if current > roygbv.len() - 1 {
                current = 0;
                println!("resetting to the start")
            };
            let check = roygbv[current];
            println!("checking {check} searching for letter {letter}");
            if letter == check {
                moves += 1;
                println!("moving once");
                println!("we found the letter {letter}");

                break;
            } else {
                moves += 1;
                println!("moving once")
            }
        }
    }
    println!("{moves}")
}
