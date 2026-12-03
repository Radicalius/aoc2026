use std::fs;
use std::process;

use clap::Parser;

mod day1;
mod day2;

pub trait Solution {
    fn part1(&self, inp: &str) -> i64;
    fn part2(&self, inp: &str) -> i64;
}

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    day: Option<u8>,
    
    #[arg(long)]
    part1: bool,

    #[arg(long)]
    part2: bool,

    #[arg(short, long)]
    sample: bool,

    #[arg(short, long)]
    puzzle: bool
}

fn read_file(fname: &str) -> String {
    match fs::read_to_string(fname) {
        Ok(s) => s,
        Err(e) => {
            println!("error opening file {}: {}", fname, e);
            process::exit(1); 
        }
    }
}

fn main() {
    let solutions: Vec<Box<dyn Solution>> = vec![
        Box::from(day1::Day1Solution{}),
        Box::from(day2::Day2Solution{})
    ];

    let args = Args::parse();

    let part_unspecified = !args.part1 && !args.part2;
    let input_unspecified = !args.sample && !args.puzzle;

    for day in 0..solutions.len() {
        if args.day.is_none() || args.day.unwrap() == (day + 1) as u8 {
            println!("day {}", day+1);
            if args.part1 || part_unspecified {
                println!("\tpart 1");
                if args.sample || input_unspecified {
                    let contents = read_file(&format!("data/day{}/sample.txt", day+1));
                    let sol = solutions[day].part1(&contents);
                    println!("\t\tsample: {}", sol);
                }

                if args.puzzle || input_unspecified {
                    let contents = read_file(&format!("data/day{}/puzzle.txt", day+1));
                    let sol = solutions[day].part1(&contents);
                    println!("\t\tpuzzle: {}", sol);
                }
            }

            if args.part2 || part_unspecified{
                println!("\tpart 2");
                if args.sample || input_unspecified {
                    let contents = read_file(&format!("data/day{}/sample.txt", day+1));
                    let sol = solutions[day].part2(&contents);
                    println!("\t\tsample: {}", sol);
                }

                if args.puzzle || input_unspecified {
                    let contents = read_file(&format!("data/day{}/puzzle.txt", day+1));
                    let sol = solutions[day].part2(&contents);
                    println!("\t\tpuzzle: {}", sol);
                }
            }
        }
    }
}
