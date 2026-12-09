use std::collections::HashMap;

use crate::{Solution, SolutionOutput};

pub struct Day1Solution {}

impl Day1Solution {
    fn parse(&self, inp: &str) -> Vec<i64> {
      let mut res: Vec<i64> = vec![];

      for line in inp.split("\n") {
        if line != "" {
          match line.parse::<i64>() {
            Ok(i) => {
              res.push(i);
            },
            Err(e) => {
              println!("warning: skipping malformatted line: {}; {:#?}", line, e);
              continue;
            }
          }
        }
      }

      return res;
    }

    fn top_or_bottom_product(&self, parsed: Vec<i64>, top: bool) -> i64 {
      let mut counts: HashMap<i64, i64> = HashMap::new();

      for elem in parsed {
        let mut prev: i64 = 0;
        if counts.contains_key(&elem) {
          prev = *counts.get(&elem).unwrap();
        }

        counts.insert(elem, prev + 1);
      }

      let mut flat = counts.iter().collect::<Vec<(&i64, &i64)>>();
      flat.sort_by(|a, b| {
        if top {
          return a.1.cmp(b.1).reverse();
        }

        return a.1.cmp(b.1)
      });

      return flat.iter().take(3).map(|a| *a.0).product();
    }
}

impl<'a> Solution<'a> for Day1Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let parsed = self.parse(inp);
    return SolutionOutput::I(self.top_or_bottom_product(parsed, true));
  }

  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    let parsed = self.parse(inp);
    return SolutionOutput::I(self.top_or_bottom_product(parsed, false));
  }
}