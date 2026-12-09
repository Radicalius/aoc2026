use crate::{Solution, SolutionOutput};

pub struct Day2Solution {}

impl Day2Solution {
  fn to_sort_score(c: char) -> i64 {
    return match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => panic!("invalid character in sort score {}", c)
    }
  }
}

impl<'a> Solution<'a> for Day2Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let mut position = 0;
    let mut dist = 0;

    for c in inp.chars() {
      let target = match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => {
          println!("warning: skipping undefined char: {}", c);
          continue;
        }
      };

      if position < target {
        dist += target-position;
      } else {
        dist += target+6-position;
      }

      position = target;
    }

    return SolutionOutput::I(dist);
  }

  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    let mut sorted = inp.chars().collect::<Vec<char>>();
    sorted.sort_by(|a,b: &char| Day2Solution::to_sort_score(*a).cmp(&Day2Solution::to_sort_score(*b)));
    return self.part1(&sorted.into_iter().collect::<String>());
  }
}