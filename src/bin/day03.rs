fn main() {
    let input = include_str!("../../inputs/day03.txt").trim();
    let ans1: u32 = part01(input);
    println!("Day 3 | Part 1: {}", ans1);

    let ans2: u32 = part02(input);
    println!("Day 3 | Part 2: {}", ans2);
}

fn part01(input: &str) -> u32 {
    let mut sum: u32 = 0;
    for line in input.lines() {
        let convert_integer: Vec<u32> = line
            .chars()
            .into_iter()
            .map(|x| x.to_digit(10).unwrap())
            .collect();

        let mut max_num = 0;

        for i in 0..convert_integer.len() {
            for j in (i + 1)..convert_integer.len() {
                max_num = max_num.max((convert_integer[i] * 10) + convert_integer[j])
            }
        }
        // println!("Log {}", max_num);
        sum += max_num;
    }

    sum
}

fn part02(input: &str) -> u32 {
    let mut sum: u32 = 0;
    for line in input.lines() {
        // let convert_line_to_integer: Vec<u32> = line
        //     .chars()
        //     .into_iter()
        //     .map(|x| x.to_digit(10).unwrap())
        //     .collect();
        // let size: usize = line.len();
        // for start in 0..12 {
        //     let end = size - (12 - start);
        //     for i in start..end {
        //         let (value, index) = convert_line_to_integer
        //     }
        // }
        
    }
    
    sum
}
