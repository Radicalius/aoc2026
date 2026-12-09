use std::collections::HashSet;

use crate::{Solution, SolutionOutput};

#[derive(Debug)]
#[derive(Copy, Clone)]
enum ButtonOp {
  Append,
  Multiply,
  Divide,
  Replace,
  Octal,
  Delete
}

#[derive(Debug)]
struct Button {
  a: Option<i64>,
  b: Option<i64>,
  op: ButtonOp
}

impl Button {
  fn eval(&self, inp: i64) -> i64 {
    return match self.op {
      ButtonOp::Append => inp*10 + self.a.unwrap(),
      ButtonOp::Delete => inp / 10,
      ButtonOp::Divide => inp / self.a.unwrap(),
      ButtonOp::Multiply =>  inp * self.a.unwrap(),
      ButtonOp::Octal => Button::base10_to_8(inp),
      ButtonOp::Replace => Button::replace(inp, self.a.unwrap(), self.b.unwrap()),
    }
  }

  fn base10_to_8(previous: i64) -> i64 {
    let mut d = 1;
    let mut p = 1;
    while d <= previous {
      d *= 8;
      p *= 10;
    }
    d /= 8;
    p /= 10;

    let mut num = 0;
    let mut remaining = previous;
    while d > 0 {
      let div = remaining / d;
      num += div * p;
      remaining -= div * d;
      d /= 8;
      p /= 10;
    }

    return num;
  }

  fn replace(start: i64, target: i64, replace: i64) -> i64 {
    let mut out = 0;
    let mut p = 1;
    let mut rem = start;
    loop {
      let mut d = rem % 10;
      if d == target {
        d = replace;
      }

      out += d * p;
      rem /= 10;
      p *= 10;

      if rem == 0 {
        break;
      }
    }

    out
  }
}

pub struct Day5Solution {}

impl Day5Solution {
  fn parse(inp: &str) -> Vec<Button> {
    let mut buttons: Vec<Button> = vec![];

    for button_def in inp.split("] [") {
      let cleaned_def = &button_def.trim().replace("[", "").replace("]", "");
      if cleaned_def.len() == 0 {
        continue;
      }

      else if cleaned_def == "bksp" {
        buttons.push(Button { a: None, b: None, op: ButtonOp::Delete });
      }

      else if cleaned_def == "oct" {
        buttons.push(Button { a: None, b: None, op: ButtonOp::Octal });
      }

      else if cleaned_def.starts_with("*") {
        let a = cleaned_def.replace("*", "").parse::<i64>().expect("error parsing mult");
        buttons.push(Button { a: Some(a), b: None, op: ButtonOp::Multiply });
      }

      else if cleaned_def.starts_with("/") {
        let a = cleaned_def.replace("/", "").parse::<i64>().expect("error parsing div");
        buttons.push(Button { a: Some(a), b: None, op: ButtonOp::Divide });
      }

      else if cleaned_def.contains("->") {
        let parts = cleaned_def.split("->").collect::<Vec<&str>>();
        let a = parts[0].parse::<i64>().expect("error parsing -> [0]");
        let b = parts[1].parse::<i64>().expect("error parsing -> [0]");
        buttons.push(Button { a: Some(a), b: Some(b), op: ButtonOp::Replace });
      }

      else {
        let a = cleaned_def.parse::<i64>().expect("error parsing mult");
        buttons.push(Button { a: Some(a), b: None, op: ButtonOp::Append });
      }
    }

    buttons
  }

  fn part1_recurse(buttons: &Vec<Button>, depth_remaining: u32, previous: i64, cache: &mut HashSet<i64>) {
    cache.insert(previous);

    if depth_remaining == 0 {
      return;
    }

    for button in buttons {
      Day5Solution::part1_recurse(buttons, depth_remaining-1, button.eval(previous), cache);
    }
  }

  fn part2_recurse(buttons: &Vec<Button>, previous: i64, set: &mut [bool; 10000]) {
    if previous >= 10000 || set[previous as usize] {
      return;
    }
    
    set[previous as usize] = true;

    for button in buttons {
      Day5Solution::part2_recurse(buttons, button.eval(previous), set);
    }
  }
}

impl<'a> Solution<'a> for Day5Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let buttons = Day5Solution::parse(inp);
    let mut cache: HashSet<i64> = HashSet::new();

    Day5Solution::part1_recurse(&buttons, 3, 0, &mut cache);

    SolutionOutput::I(cache.iter().sum())
  }
  
  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    let buttons = Day5Solution::parse(inp);
    let mut cache: [bool; 10000] = [false; 10000];

    Day5Solution::part2_recurse(&buttons, 0, &mut cache);

    let mut sum: i64 = 0;
    for i in 0..10000 {
      if cache[i] {
        sum += i as i64;
      }
    }

    SolutionOutput::I(sum)
  }
}