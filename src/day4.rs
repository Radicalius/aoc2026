use crate::{Solution, SolutionOutput};

pub struct Day4Solution {}

impl Day4Solution {
  fn price_barcode(barcode: &str) -> i64 {
    let chars: Vec<char> = barcode.chars().collect();
    let mut barcode_cost = 1;

    'o: for l in 1..chars.len() {
      for s in 0..l {
        let mut i = s;
        let mut c: Option<char> = None;
        while i < chars.len() {
          if c.is_none() && chars[i] != '?' {
            c = Some(chars[i]);
          } else if chars[i] != '?' && chars[i] != c.unwrap_or(' ') {
            barcode_cost += 1;
            continue 'o;
          }

          i += l;
        }
      }

      break;
    }

    barcode_cost
  }
}

impl<'a> Solution<'a> for Day4Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let mut cost: i64 = 0;
    for barcode in inp.split("\n") {
      if barcode.len() == 0 {
        continue;
      }

      cost += Day4Solution::price_barcode(barcode);
    }

    return SolutionOutput::I(cost);
  }

  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    return SolutionOutput::I(Day4Solution::price_barcode(&inp.replace("\n", "")));
  }
}