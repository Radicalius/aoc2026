use crate::{Solution, SolutionOutput};

struct SparseSet {
  elems: Vec<(u32, u32)>,
  sparse: Vec<bool>
}

impl SparseSet {
  fn new(l: usize) -> SparseSet {
    let mut sparse: Vec<bool> = Vec::new();
    sparse.resize(l, false);

    return SparseSet { 
      elems: Vec::new(), 
      sparse: sparse
    }
  }

  fn insert(&mut self, inp: &(u32, u32)) {
    self.elems.push(*inp);
    self.sparse[(inp.1 * inp.0) as usize] = true;
  }

  fn contains(&self, inp: &(u32, u32)) -> bool {
    return self.sparse[(inp.1 * inp.0) as usize];
  }
}

pub struct Day3Solution {}

impl Day3Solution {
  fn parse(inp: &str) -> SparseSet {
    let mut res: SparseSet = SparseSet::new(inp.len());
    for (i, line) in inp.split("\n").enumerate() {
      for (j, char) in line.chars().enumerate() {
        if char == '#' {
          res.insert(&(i as u32, j as u32));
        }
      }
    }
    
    res
  }
}

impl<'a> Solution<'a> for Day3Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let parsed = Day3Solution::parse(inp);
    let mut count = 0;

    for elem1 in &parsed.elems {
      for elem2 in &parsed.elems {
        if elem1.0 >= elem2.0 || elem1.1 >= elem2.1 {
          continue;
        }

        if elem2.0 - elem1.0 != elem2.1 - elem1.1 {
          continue;
        }

        if !parsed.contains(&(elem1.0, elem2.1)) || !parsed.contains(&(elem2.0, elem1.1)) {
          continue;
        }

        count += 1;
      }
    }

    return SolutionOutput::I(count);
  }

  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    let parsed = Day3Solution::parse(inp);
    let mut count = 0;

    for elem1 in &parsed.elems {
      for elem2 in &parsed.elems {
        if elem1.0 >= elem2.0 || elem1.1 > elem2.1 {
          continue;
        }

        let ax = elem1.0 as f32;
        let ay = elem1.1 as f32;
        let bx = elem2.0 as f32;
        let by = elem2.1 as f32;

        let centerx = ax + (bx - ax) / 2.0;
        let centery = ay + (by - ay) / 2.0;
        let hx = ax - centerx;
        let hy      = ay - centery;

        let cx = centerx - hy;
        let cy = centery + hx;
        let dx = centerx + hy;
        let dy = centery - hx;

        if (cx as u32) as f32 != cx || 
           (cy as u32) as f32 != cy ||
           (dx as u32) as f32 != dx ||
           (dy as u32) as f32 != dy {
            continue;
           }  

        if !parsed.contains(&(cx as u32, cy as u32)) ||
           !parsed.contains(&(dx as u32, dy as u32)) {
          continue;
        }

        count += 1;
      }
    }

    return SolutionOutput::I(count);
  }
}