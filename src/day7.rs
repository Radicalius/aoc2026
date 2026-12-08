use std::collections::{HashMap, HashSet};

use crate::{Solution, day7::LocationInstructionType::{Absolute, Between, Relative}};

#[derive(Debug)]
enum LocationInstructionType {
  Absolute,
  Relative,
  Between
}

#[derive(Debug)]
struct LocationInstruction<'a> {
  instruction_type: LocationInstructionType,
  target: &'a str,
  x: i64,
  y: i64,
  a: Option<&'a str>,
  b: Option<&'a str>
}

impl<'a> LocationInstruction<'a> {
  fn new(inp: &'a str) -> LocationInstruction<'a> {
    if inp.contains("is at") {
      let parts = inp.split(" is at ").collect::<Vec<&'a str>>();
      let coords = parts[1].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      return LocationInstruction { instruction_type: Absolute, target: parts[0], x, y, a: None, b: None };
    }

    if inp.contains("between") {
      let parts = inp.split(" is between ").collect::<Vec<&'a str>>();
      let operands = parts[1].split(" and ").collect::<Vec<&'a str>>();
      return LocationInstruction { instruction_type: Between, target: parts[0], x: 0, y: 0, a: Some(operands[0]), b: Some(operands[1]) }
    }

    if inp.contains("from") {
      let parts = inp.split(" is ").collect::<Vec<&'a str>>();
      let parts2 = parts[1].split(" from ").collect::<Vec<&'a str>>();
      let coords = parts2[0].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      return LocationInstruction { instruction_type: Relative, target: parts[0], x: x, y: y, a: Some(parts2[1]), b: None }
    }

    panic!("malformed instruction: {}", inp);
  }

  fn evaluate(&self, sol: &mut HashMap<&'a str, (i64, i64)>) -> Option<(i64, i64)> {
    return match self.instruction_type {
      Absolute =>  Some((self.x, self.y)),
      Relative => match sol.get(self.a.unwrap()) {
        Some(x) => Some((x.0 + self.x, x.1 + self.y)),
        None => None
      },
      Between => {
        let a_opt = sol.get(self.a.unwrap());
        let b_opt = sol.get(self.b.unwrap());
        if a_opt.is_none() || b_opt.is_none() {
          return None
        }

        let a= a_opt.unwrap();
        let b = b_opt.unwrap();

        let dx = (b.0 - a.0) / 2;
        let dy = (b.1 - a.1) / 2;

        Some((a.0 + dx, a.1 + dy))
      }
    };
  }
}

pub struct Day7Solution {}

impl Day7Solution {
  fn parse<'a>(inp: &'a str) -> Vec<LocationInstruction<'a>> {
    let mut res: Vec<LocationInstruction<'a>> = vec![];
    for line in inp.split("\n") {
      if line.len() == 0 {
        continue;
      }

      let instr = LocationInstruction::new(line);
      res.push(instr);
    }

    res
  }
}

impl Solution for Day7Solution {
  fn part1(&self, inp: &str) -> i64 {
    let instr = Day7Solution::parse(inp);
    let mut sol: HashMap<&str, (i64, i64)> = HashMap::new();
    
    for i in 0..100 {
      let mut changed = false;

      for inst in &instr {
        if !sol.contains_key(&inst.target) {
          let eval = inst.evaluate(&mut sol);
          if eval.is_some() {
            sol.insert(inst.target, eval.unwrap());
            changed = true;
          }
        }
      }

      if !changed {
        break;
      }
    }

    let res = sol.get("SHOVEL").unwrap();
    res.0 * 1000000 + res.1
  }

  fn part2(&self, inp: &str) -> i64 {
    0
  }
}