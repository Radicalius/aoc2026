use core::num;
use std::collections::HashSet;

use regex::{Captures, Regex};

use crate::Solution;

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
    let mut p = 0;
    while d <= previous {
      d *= 8;
      p += 1;
    }
    d /= 8;
    p -= 1;

    let mut num = 0;
    let mut remaining = previous;
    while d > 0 {
      let div = (remaining / d);
      num += div * (10 as i64).pow(p as u32);
      remaining -= div * d;
      d /= 8;
      p -= 1;
    }

    return num;
  }

  fn replace(start: i64, target: i64, replace: i64) -> i64 {
    let mut out = 0;
    let mut p = 0;
    let mut rem = start;
    loop {
      let mut d = rem % 10;
      if d == target {
        d = replace;
      }

      out += d * (10 as i64).pow(p);
      rem /= 10;
      p += 1;

      if rem == 0 {
        break;
      }
    }

    out
  }
}

pub struct Day5Solution {}

impl Day5Solution {
  fn capture_to_int(cap: &Captures<'_>, ind: usize) -> Result<i64, bool> {
    let at_ind = match cap.get(ind) {
        Some(s) => s,
        None => return Err(true)
    };

    let at_ind_str = at_ind.as_str();

    return match at_ind_str.parse::<i64>() {
      Ok(s) => Ok(s),
      Err(_) => Err(true)
    };
  }

  fn parse_button_type(buttons: &mut Vec<Button>, inp: &str, regex: &str, parse_a: bool, parse_b: bool, op: ButtonOp) {
    let re = Regex::new(regex).unwrap();
    for cap in re.captures_iter(inp) {
      let mut a: Option<i64> = None;
      let mut b: Option<i64> = None;

      if parse_a {
        a = match Day5Solution::capture_to_int(&cap, 1) {
          Ok(a) => Some(a),
          Err(m) => {
            println!("warning: skipping malformed button input");
            return;
          }
        };
      }

      if parse_b {
        b = match Day5Solution::capture_to_int(&cap, 2) {
          Ok(a) => Some(a),
          Err(m) => {
            println!("warning: skipping malformed button input: {}", m);
            return;
          }
        };
      }

      buttons.push(Button { a: a, b: b, op: op });
    }
  }

  fn parse(inp: &str) -> Vec<Button> {
    let mut buttons: Vec<Button> = vec![];

    Day5Solution::parse_button_type(&mut buttons, inp, r"\[(\d)\]", true, false, ButtonOp::Append);
    Day5Solution::parse_button_type(&mut buttons, inp, r"\[\*(\d)\]", true, false, ButtonOp::Multiply);
    Day5Solution::parse_button_type(&mut buttons, inp, r"\[/(\d)\]", true, false, ButtonOp::Divide);
    Day5Solution::parse_button_type(&mut buttons, inp, r"\[(\d)->(\d)\]", true, true, ButtonOp::Replace);
    Day5Solution::parse_button_type(&mut buttons, inp, r"\[oct\]", false, false, ButtonOp::Octal);
    Day5Solution::parse_button_type(&mut buttons, inp, r"\[bksp\]", false, false, ButtonOp::Delete);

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

  fn part2_recurse(buttons: &Vec<Button>, previous: i64, cache: &mut HashSet<i64>) {
    if previous >= 10000 || cache.contains(&previous) {
      return;
    }
    
    cache.insert(previous);

    for button in buttons {
      Day5Solution::part2_recurse(buttons, button.eval(previous), cache);
    }
  }
}

impl Solution for Day5Solution {
  fn part1(&self, inp: &str) -> i64 {
    let buttons = Day5Solution::parse(inp);
    let mut cache: HashSet<i64> = HashSet::new();

    Day5Solution::part1_recurse(&buttons, 3, 0, &mut cache);

    cache.iter().sum()
  }
  
  fn part2(&self, inp: &str) -> i64 {
    let buttons = Day5Solution::parse(inp);
    let mut cache: HashSet<i64> = HashSet::new();

    Day5Solution::part2_recurse(&buttons, 0, &mut cache);

    cache.iter().sum()
  }
}