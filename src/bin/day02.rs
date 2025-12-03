fn main() {
    let input = include_str!("../../inputs/day02.txt").trim();
    let ans1: u64 = part01(input);
    println!("Day 2 | Part 1: {}", ans1);

    let ans2: u64 = part02(input);
    println!("Day 2 | Part 2: {}", ans2);
}

fn part01(input: &str) -> u64 {
    let mut count: u64 = 0;
    for product_id in input.split(',') {
        let (start, end) = product_id.trim().split_once('-').unwrap();
        for i in start.trim().parse::<u64>().unwrap()..=end.trim().parse::<u64>().unwrap() {
            let s = i.to_string();
            if s.len() % 2 != 0 {
                continue;
            }
            let mid = s.len() / 2;
            let (first, second) = s.split_at(mid);
            if first == second {
                count += i;
            }
        }
    }

    count
}

fn part02(input: &str) -> u64 {
    let mut count: u64 = 0;
    for product_id in input.split(',') {
        let (start, end) = product_id.trim().split_once('-').unwrap();
        for i in start.trim().parse::<u64>().unwrap()..=end.trim().parse::<u64>().unwrap() {
            let s = i.to_string();
            let s_byte = &s.as_bytes();
            let mid = s_byte.len() / 2;
            let mut found: bool = false;
            for j in 1..=mid {
                if s_byte.len() % j == 0 {
                    let mut chunk = s_byte.chunks(j);
                    let first_chunk = chunk.next().unwrap();

                    if chunk.all(|c| &c == &first_chunk) {
                        found = true;
                        break;
                    }
                }
            }
            if found {
                count += i;
            }
        }
    }

    count
}
