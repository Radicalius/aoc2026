use std::collections::HashMap;

use crate::{Solution, SolutionOutput};

#[derive(Debug, Clone)]
struct LocationInstruction<'a> {
  target: &'a str,
  x: i64,
  y: i64,
  a: Option<&'a str>,
  b: Option<&'a str>,
  coef_a: f64,
  coef_b: f64
}

impl<'a> LocationInstruction<'a> {
  fn parse(inp: &'a str) -> Vec<LocationInstruction<'a>> {
    let mut res: Vec<LocationInstruction<'a>> = vec![];

    if inp.contains("is at") {
      let parts = inp.split(" is at ").collect::<Vec<&'a str>>();
      let coords = parts[1].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      res.push(LocationInstruction { 
        target: parts[0], 
        x, 
        y, 
        a: None, 
        b: None, 
        coef_a: 0.0, 
        coef_b: 0.0 });
    }

    if inp.contains("between") {
      let parts = inp.split(" is between ").collect::<Vec<&'a str>>();
      let operands = parts[1].split(" and ").collect::<Vec<&'a str>>();
      res.push(LocationInstruction { 
        target: parts[0], 
        x: 0, 
        y: 0, 
        a: Some(operands[0]), 
        b: Some(operands[1]), 
        coef_a: 1.0/2.0,
        coef_b: 1.0/2.0 
      });

      res.push(LocationInstruction { 
        target: operands[0], 
        x: 0, 
        y: 0, 
        a: Some(parts[0]), 
        b: Some(operands[1]), 
        coef_a: 2.0,
        coef_b: -1.0
      });

      res.push(LocationInstruction { 
        target: operands[1], 
        x: 0, 
        y: 0, 
        a: Some(parts[0]), 
        b: Some(operands[0]), 
        coef_a: 2.0,
        coef_b: -1.0
      });
    }

    if inp.contains("from") {
      let parts = inp.split(" is ").collect::<Vec<&'a str>>();
      let parts2 = parts[1].split(" from ").collect::<Vec<&'a str>>();
      let coords = parts2[0].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      res.push(LocationInstruction {
        target: parts[0], 
        x: x, 
        y: y, 
        a: Some(parts2[1]), 
        b: None, 
        coef_a: 1.0,
        coef_b: 0.0,
      });

      res.push(LocationInstruction {
        target: parts2[1], 
        x: -x, 
        y: -y, 
        a: Some(parts[0]), 
        b: None, 
        coef_a: 1.0,
        coef_b: 0.0,
      });
    }

    res
  }

  fn evaluate(&self, sol: &mut HashMap<&'a str, (i64, i64)>) -> Option<(i64, i64)> {
    if self.a.is_some() && sol.get(self.a.unwrap()).is_none() {
      return None;
    }

    if self.b.is_some() && sol.get(self.b.unwrap()).is_none() {
      return None;
    }

    let mut res = (self.x as f64,self.y as f64);

    if self.a.is_some() {
      let a_coords = sol.get(self.a.unwrap()).unwrap();
      res = (
        res.0 + a_coords.0 as f64 * self.coef_a,
        res.1 + a_coords.1 as f64 * self.coef_a,
      );
    }

    if self.b.is_some() {
      let b_coords = sol.get(self.b.unwrap()).unwrap();
      res = (
        res.0 + b_coords.0 as f64 * self.coef_b,
        res.1 + b_coords.1 as f64 * self.coef_b,
      );
    }

    Some((res.0 as i64, res.1 as i64))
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

      let instr = LocationInstruction::parse(line);
      res.extend(instr);
    }

    res
  }

  fn apply_rules<'a>(instr: &Vec<LocationInstruction<'a>>) -> HashMap<&'a str, (i64, i64)> {
    let mut sol: HashMap<&'a str, (i64, i64)> = HashMap::new();
    let mut changed = true;
    while changed {
      changed = false;
      for inst in instr {
        if !sol.contains_key(&inst.target) {
          let eval = inst.evaluate(&mut sol);
          if eval.is_some() {
            sol.insert(inst.target, eval.unwrap());
            changed = true;
          }
        }
      }
    }

    sol
  }
}

impl Solution for Day7Solution {
  fn part1(&self, inp: &str) -> SolutionOutput {
    let instr = Day7Solution::parse(inp);
    
    let sol = Day7Solution::apply_rules(&instr);

    let res = sol.get("SHOVEL").unwrap();
    SolutionOutput::Coord(*res)
  }

  fn part2(&self, inp: &str) -> SolutionOutput {
    let instr = Day7Solution::parse(inp);

    let sol = Day7Solution::apply_rules(&instr);

    println!("{:?}", sol.len());

    if sol.get("X").is_some() {
      return SolutionOutput::Coord(*sol.get("X").unwrap());
    }

    SolutionOutput::Coord((0,0))
  }
}