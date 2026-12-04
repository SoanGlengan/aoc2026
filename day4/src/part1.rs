pub fn part1() {
    let input = include_str!("input.txt");
    let input: Vec<&str> = input.split("\n").collect();
    let input = input
        .iter()
        .map(|x| x.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let roygbv = String::from("roygbv").chars().collect::<Vec<_>>();
    for barcode in input {
        for (x, color) in barcode.iter().enumerate() {
            if color == &'?' {
                continue;
            }

            test(&Vec::from(['v', 'y']), &barcode)
        }
    }
    fn test(sequence: &Vec<char>, line: &Vec<char>) -> bool {
        let sequence = sequence.repeat(line.len() / sequence.len());
        for (x, bar) in line.iter().enumerate() {
            if bar != sequence[x] && bar != '?' {
                return false;
            } else {
                continue;
            }
        }
    }
}
