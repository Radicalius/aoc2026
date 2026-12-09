use std::io::SeekFrom::Start;

use crate::{Solution, SolutionOutput};

#[derive(Debug)]
struct PasswordInput<'b> {
  seed: &'b str,
  start: usize,
  length: usize
}

pub struct Day8Solution {}

impl Day8Solution {
  fn parse<'b>(inp: &'b str) -> PasswordInput<'b> {
    let mut res = PasswordInput{ seed: "", start: 0, length: 0 };
    for line in inp.split("\n") {
      let parts = line.split(": ").collect::<Vec<&str>>();
      if parts.len() < 2 {
        continue;
      }

      if parts[0] == "Seed" {
        res.seed = parts[1];
      }

      if parts[0].contains("start") {
        res.start = match parts[1].parse::<usize>() {
          Ok(x) => x,
          Err(e) => panic!("error parsing start: {}", e)
        }
      }

      if parts[0].contains("length") {
        res.length = match parts[1].parse::<usize>() {
          Ok(x) => x,
          Err(e) => panic!("error parsing start: {}", e)
        }
      }
    }

    res
  }
}

impl<'a> Solution for Day8Solution {
  fn part1(&self, inp: &str) -> SolutionOutput {
    let pass = Day8Solution::parse(inp);

    let mut chars = pass.seed.chars().collect::<Vec<char>>();
    let mut step = 1;
    while chars.len() < (pass.start + pass.length) {
      for i in 0..step {
        chars.push(chars[step-1+step-1-i]);
      }
      step += 1;
    }

    let sol = chars[(pass.start-1)..(pass.start-1+pass.length)].iter().collect::<String>();
    //let sol = chars.iter().collect::<String>();
    SolutionOutput::Str(sol)
  }

  fn part2(&self, inp: &str) -> SolutionOutput {
    SolutionOutput::Str(String::new())
  }
}