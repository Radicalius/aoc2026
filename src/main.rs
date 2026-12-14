use std::fmt::Debug;
use std::fmt::Display;
use std::fs;
use std::process;
use std::time::Instant;

use clap::Parser;

use crate::day8::Day8Solution;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day10;

#[derive(Debug)]
pub enum SolutionOutput {
    I(i64),
    Str(String),
    Coord((i64, i64))
}

impl<'a> Display for SolutionOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return match self {
            SolutionOutput::I(i) => Display::fmt(i,f),
            SolutionOutput::Str(s) => Display::fmt(s,f),
            SolutionOutput::Coord(c) => write!(f, "({},{})", c.0, c.1)
        }
    }
}

pub trait Solution {
    fn part1(&self, inp: &str) -> SolutionOutput;
    fn part2(&self, inp: &str) -> SolutionOutput;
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
    input: Option<String>
}

fn main() {
    let solutions: Vec<Box<dyn Solution>> = vec![
        Box::from(day1::Day1Solution{}),
        Box::from(day2::Day2Solution{}),
        Box::from(day3::Day3Solution{}),
        Box::from(day4::Day4Solution{}),
        Box::from(day5::Day5Solution{}),
        Box::from(day6::Day6Solution{}),
        Box::from(day7::Day7Solution{}),
        Box::from(day8::Day8Solution{}),
        Box::from(day8::Day8Solution{}),
        Box::from(day10::Day10Solution{})
    ];

    let args = Args::parse();

    let part_unspecified = !args.part1 && !args.part2;

    for day in 0..solutions.len() {
        if args.day.is_none() || args.day.unwrap() == (day + 1) as u8 {
            println!("day {}", day+1);

            let dir = format!("data/day{}", day+1);
            let files = std::fs::read_dir(&dir);
            let unwrapped_files = match files {
                Ok(f) => f,
                Err(e) => {
                    println!("skipping path {} due to error listing files: {}", dir, e);
                    continue;
                }
            };

            let mut file_pairs: Vec<(String, String)> = vec![];

            for entry in unwrapped_files {
                let file = match entry {
                    Ok(f) => f,
                    Err(e) => {
                        println!("skipping file due to error loading metadata: {}", e);
                        continue;
                    }
                };

                let file_name = match file.file_name().into_string() {
                    Ok(s) => s,
                    Err(e) => {
                        println!("skipping file due to unparsable filename: {}", e.display());
                        continue;
                    }
                };

                if let Some(input) = args.input.as_deref() {
                    if input != file_name.as_str() {
                        continue;
                    }
                }

                let cont = match fs::read_to_string(file.path()) {
                    Ok(s) => s,
                    Err(e) => {
                        println!("error opening file {}: {}", file.path().to_string_lossy(), e);
                        process::exit(1); 
                    }
                };

                file_pairs.push((file_name, cont));
            }

            if args.part1 || part_unspecified {
                println!("\tpart 1");

                for file_pair in &file_pairs {
                    let start = Instant::now();
                    let sol = solutions[day].part1(&file_pair.1);
                    println!("\t\t{}: {} ({} ms)", file_pair.0, sol, start.elapsed().as_micros() as f32 / 1000.0);
                }
            }

            if args.part2 || part_unspecified{
                println!("\tpart 2");

                for file_pair in &file_pairs {
                    let start = Instant::now();
                    let sol = solutions[day].part2(&file_pair.1);
                    println!("\t\t{}: {} ({} ms)", file_pair.0, sol, start.elapsed().as_micros() as f32 / 1000.0);
                }
            }
        }
    }
}
