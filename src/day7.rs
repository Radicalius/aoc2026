use std::collections::HashMap;

use crate::{Solution, SolutionOutput, day7::LocationInstructionType::{Absolute, Between, Relative}};

#[derive(Debug, PartialEq, Clone)]
enum LocationInstructionType {
  Absolute,
  Relative,
  Between
}

#[derive(Debug, Clone)]
struct LocationInstruction<'a> {
  instruction_type: LocationInstructionType,
  target: &'a str,
  x: i64,
  y: i64,
  a: Option<&'a str>,
  b: Option<&'a str>,
  coef: f64
}

impl<'a> LocationInstruction<'a> {
  fn new(inp: &'a str) -> LocationInstruction<'a> {
    if inp.contains("is at") {
      let parts = inp.split(" is at ").collect::<Vec<&'a str>>();
      let coords = parts[1].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      return LocationInstruction { instruction_type: Absolute, target: parts[0], x, y, a: None, b: None, coef: 0.0 };
    }

    if inp.contains("between") {
      let parts = inp.split(" is between ").collect::<Vec<&'a str>>();
      let operands = parts[1].split(" and ").collect::<Vec<&'a str>>();
      return LocationInstruction { instruction_type: Between, target: parts[0], x: 0, y: 0, a: Some(operands[0]), b: Some(operands[1]), coef: 0.5 }
    }

    if inp.contains("from") {
      let parts = inp.split(" is ").collect::<Vec<&'a str>>();
      let parts2 = parts[1].split(" from ").collect::<Vec<&'a str>>();
      let coords = parts2[0].split(",").collect::<Vec<&'a str>>();
      let x = coords[0].trim().parse::<i64>().unwrap();
      let y = coords[1].trim().parse::<i64>().unwrap();
      return LocationInstruction { instruction_type: Relative, target: parts[0], x: x, y: y, a: Some(parts2[1]), b: None, coef: 0.0 }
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

        let dx = ((b.0 - a.0) as f64 * self.coef) as i64;
        let dy = ((b.1 - a.1) as f64 * self.coef) as i64;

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
    let mut instr = Day7Solution::parse(inp);
    let mut inst_map: HashMap<&str, Vec<&LocationInstruction<'_>>> = HashMap::new();

    let mut derived: Vec<LocationInstruction<'_>> = vec![];
    for inst in &instr {
      if inst.instruction_type == Relative {
        let rev_rule = LocationInstruction { instruction_type: Relative, target: inst.a.unwrap(), x: -inst.x, y: -inst.y, a: Some(inst.target), b: None, coef: 0.0 };
        derived.push(rev_rule);
      }
    }

    instr.extend(derived);

    for inst in &instr {
      if !inst_map.contains_key(inst.target) {
        inst_map.insert(inst.target, vec![]);
      }

      inst_map.get_mut(inst.target).unwrap().push(inst);
    }

    derived = vec![];

    for inst in &instr {
      if inst.instruction_type == Between {
        if inst_map.contains_key(inst.a.unwrap()) {
          for inst2 in inst_map.get(inst.a.unwrap()).unwrap() {
            if inst2.instruction_type == Relative && inst2.a.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Relative, target: inst.b.unwrap(), x: 2 * inst2.x, y: 2 * inst2.y, a: inst.a, b: None, coef: 0.0 });
              derived.push(LocationInstruction { instruction_type: Relative, target: inst.a.unwrap(), x: -2 * inst2.x, y: -2 * inst2.y, a: inst.b, b: None, coef: 0.0 });
            }

            if inst2.instruction_type == Between && inst2.a.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Between, target: inst.target, x: 0, y: 0, a: inst.b, b: inst2.b, coef: 1.0/3.0 });
              derived.push(LocationInstruction { instruction_type: Between, target: inst2.target, x: 0, y: 0, a: inst2.b, b: inst.b, coef: 1.0/3.0 });
            }

            if inst2.instruction_type == Between && inst2.b.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Between, target: inst.target, x: 0, y: 0, a: inst.b, b: inst2.a, coef: 1.0/3.0 });
              derived.push(LocationInstruction { instruction_type: Between, target: inst2.target, x: 0, y: 0, a: inst2.a, b: inst.b, coef: 1.0/3.0 });
            }
          }
        }

        if inst_map.contains_key(inst.b.unwrap()) {
          for inst2 in inst_map.get(inst.b.unwrap()).unwrap() {
            if inst2.instruction_type == Relative && inst2.a.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Relative, target: inst.a.unwrap(), x: 2 * inst2.x, y: 2 * inst2.y, a: inst.b, b: None, coef: 0.0 });
              derived.push(LocationInstruction { instruction_type: Relative, target: inst.b.unwrap(), x: -2 * inst2.x, y: -2 * inst2.y, a: inst.a, b: None, coef: 0.0 });
            }

            if inst2.instruction_type == Between && inst2.a.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Between, target: inst.target, x: 0, y: 0, a: inst.a, b: inst2.b, coef: 1.0/3.0 });
              derived.push(LocationInstruction { instruction_type: Between, target: inst2.target, x: 0, y: 0, a: inst2.b, b: inst.a, coef: 1.0/3.0 });
            }

            if inst2.instruction_type == Between && inst2.b.unwrap() == inst.target {
              derived.push(LocationInstruction { instruction_type: Between, target: inst.target, x: 0, y: 0, a: inst.a, b: inst2.a, coef: 1.0/3.0 });
              derived.push(LocationInstruction { instruction_type: Between, target: inst2.target, x: 0, y: 0, a: inst2.a, b: inst.a, coef: 1.0/3.0 });
            }
          }
        }
      }
    }

    instr.extend(derived);

    //println!("{:#?}", instr);

    let sol = Day7Solution::apply_rules(&instr);

    println!("{:?}", sol.len());

    if sol.get("X").is_some() {
      return SolutionOutput::Coord(*sol.get("X").unwrap());
    }

    SolutionOutput::Coord((0,0))
  }
}