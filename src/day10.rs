use std::collections::HashSet;

use crate::{Solution, SolutionOutput};

#[derive(Copy, Clone, PartialEq)]
enum Tile {
  Open,
  Wall,
  Shelter,
}

struct Board {
  robots: Vec<(usize, usize)>,
  board: Vec<Vec<Tile>>
}

impl Board {
  fn new() -> Board {
    Board { robots: vec![], board: vec![] }
  }

  fn parse_row(&mut self, inp: &str) {
    let mut row: Vec<Tile> = vec![];
    let mut x = 0;
    let y = self.board.len();

    for c in inp.chars() {
      let tile = match c {
        '#' => Tile::Wall,
        '.' => Tile::Open,
        'S' => Tile::Shelter,
        '@' => Tile::Open,
        _ => panic!("invalid char: {}", c)
      };

      if c == '@' {
        self.robots.push((x, y));
      }

      row.push(tile);
      x+=1;
    }

    self.board.push(row);
  }

  fn get(&self, x: usize, y: usize) -> Tile {
    match self.board.get(y) {
      Some(r) => match r.get(x) {
        Some(t) => *t,
        None => Tile::Wall
      },
      None => Tile::Wall
    }
  }
}

pub struct Day10Solution {}

impl Day10Solution {
  fn parse(inp: &str) -> Vec<Board> {
    let mut res: Vec<Board> = vec![];
    let mut cur_board = Board::new();
    for line in inp.split("\n") {
      if line == "" {
        res.push(cur_board);
        cur_board = Board::new();
        continue;
      }

      cur_board.parse_row(line);
    }

    res
  }

  fn find_shelter(b: &Board, x: usize, y: usize, visited: &mut HashSet<(usize, usize)>) -> usize {
    visited.insert((x, y));
    
    if b.get(x, y) == Tile::Shelter {
      return 0;
    }

    let mut m = 100000000;

    for off in vec![(1,0), (0,1), (-1,0), (0, -1)] {
      let nx = (x as i32 + off.0) as usize;
      let ny = (y as i32 + off.1) as usize;
      if visited.contains(&(nx, ny)) {
        continue;
      }

      if b.get(nx, ny) == Tile::Wall {
        continue;
      }

      let res = Day10Solution::find_shelter(b, nx, ny, visited);
      if res < m {
        m = res;
      }
    }

    m + 1
  }
}

impl Solution for Day10Solution {
  fn part1(&self, inp: &str) -> SolutionOutput {
    let boards = Day10Solution::parse(inp);

    let mut res = 1 as i64;
    for board in &boards {
      let mut sum = 0;
      for robot in &board.robots {
        let res = Day10Solution::find_shelter(board, robot.0, robot.1, &mut HashSet::new());
        sum += res;
      }

      res *= sum as i64;
    }

    SolutionOutput::I(res)
  }

  fn part2(&self, inp: &str) -> SolutionOutput {
    SolutionOutput::I(0)
  }
}