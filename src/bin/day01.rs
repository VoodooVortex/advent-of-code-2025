fn main() {
    let input = include_str!("../../inputs/day01.txt");
    let start: i32 = 50;
    let ans1 = part01(start, input);
    println!("Day 1 | Part 1: {}", ans1);

    let ans2 = part02(start, input);
    println!("Day 1 | Part 2: {}", ans2);
}

fn part01(mut start: i32, input: &str) -> i32 {
    let mut count: i32 = 0;
    const SIZE: i32 = 100;
    for token in input.split_whitespace() {
        let (dir_str, step_str) = token.split_at(1);
        let step: i32 = step_str.parse().unwrap();

        if dir_str.chars().next() == Some('L') {
            start = (start - step).rem_euclid(SIZE);
        } else if dir_str.chars().next() == Some('R') {
            start = (start + step).rem_euclid(SIZE);
        }

        if start == 0 {
            count += 1;
        }
    }
    count
}

fn part02(mut start: i32, input: &str) -> i32 {
    let mut count: i32 = 0;
    const SIZE: i32 = 100;
    for token in input.split_whitespace() {
        let (dir_str, step_str) = token.split_at(1);
        let step: i32 = step_str.parse().unwrap();

        for _ in 0..step {
            if dir_str.chars().next() == Some('L') {
                start = (start - 1).rem_euclid(SIZE);
            } else {
                start = (start + 1).rem_euclid(SIZE);
            }

            if start == 0 {
                count += 1;
            }
        }
    }
    count
}
