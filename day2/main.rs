use std::env;
use std::fs::File;
use std::io::{Error, BufRead, BufReader};

struct Robot {
    steps: usize,
    current_space: char,
}

const STEPS: [char; 6] = ['r','o','y','g','b','v'];

fn main() -> Result<(), Error> {
    let all_args: Vec<String> = env::args().collect();
    let args = &all_args[1..];
    let default_path = String::from("example_1");
    let path = &args.get(0).unwrap_or(&default_path);
    let result_one = solve_puzzle(&path)?;
    let result_two = solve_puzzle_two(&path)?;
    println!("puzzle 1 solution is {}", result_one);
    println!("puzzle 2 solution is {}", result_two);
    Ok(())
}

fn read_lines(path: &str) -> Result<impl Iterator<Item = Result<String, Error>>, Error> {
    Ok(BufReader::new(File::open(path)?).lines())
}

fn solve_puzzle(path: &str) -> Result<usize, Error> {
    let mut rob = Robot{steps: 0, current_space: 'r'};
    for line in read_lines(&path)? {
        let line = line?;
        for inst in line.chars() {
            let rob_index = STEPS.iter().position(|&c| c == rob.current_space).unwrap_or(0);
            let next_index = STEPS.iter().position(|&c| c == inst).unwrap_or(0);
            rob.steps += calc_distance(rob_index, next_index);
            rob.current_space = inst;
        }
    }
    Ok(rob.steps)
}

fn solve_puzzle_two(path: &str) -> Result<usize, Error> {
    let mut rob = Robot{steps: 0, current_space: 'r'};
    
    for line in read_lines(&path)? {
        let line = line?;
        let instructions = arrange_instructions(rob.current_space, line.chars().collect());
        for inst in instructions {
            let rob_index = STEPS.iter().position(|&c| c == rob.current_space).unwrap_or(0);
            let next_index = STEPS.iter().position(|&c| c == inst).unwrap_or(0);
            rob.steps += calc_distance(rob_index, next_index);
            rob.current_space = inst;
        }
    }
    Ok(rob.steps)
}

fn calc_distance(from: usize, to: usize) -> usize {
    let n = STEPS.len();
    (to + n - from - 1) % n + 1 
}

fn arrange_instructions(current_space: char, mut instructions: Vec<char>) -> Vec<char> {
    let curr_index = STEPS.iter().position(|&c| c == current_space).unwrap_or(0);
    let get_distance_for_char =  |c: char| {
        let i = STEPS.iter().position(|&ch| ch == c).unwrap_or(0);
        calc_distance(curr_index, i)
    };
    instructions.sort_by(|a,b| {
        let a_dist = get_distance_for_char(*a);
        let b_dist = get_distance_for_char(*b);
        b_dist.cmp(&a_dist)
    });
    return instructions
}