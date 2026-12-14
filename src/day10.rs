use std::cmp::Reverse;
use std::collections::{HashMap, HashSet, LinkedList};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use priority_queue::PriorityQueue;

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

#[derive(Clone)]
struct BoardState {
  parent: Rc<Board>,
  bot_pos: Vec<(usize, usize)>,
  dist: i64
}

impl BoardState {
  fn new(b: Rc<Board>) -> BoardState {
    BoardState { parent: b.clone(), bot_pos: b.robots.clone(), dist: 0 }
  }

  fn mov(&self, dx: i64, dy: i64) -> BoardState {
    let mut new_bots = Vec::new();
    for bot in &self.bot_pos {
      let nx = (bot.0 as i64 + dx) as usize;
      let ny = (bot.1 as i64 + dy) as usize;
      if self.parent.get(nx, ny) != Tile::Wall {
        new_bots.push((nx, ny));
      } else {
        new_bots.push(bot.clone());
      }
    }

    BoardState { parent: self.parent.clone(), bot_pos: new_bots, dist: self.dist + 1 }
  }

  fn finished(&self) -> bool {
    for pos in &self.bot_pos {
      if self.parent.get(pos.0, pos.1) != Tile::Shelter {
        return false;
      }
    }

    return true;
  }

  fn heuristic(&self, cache: &mut HashMap<(usize, usize), usize>) -> i64 {
    let mut m = 0;

    for bot in &self.bot_pos {
      let mut n = 0;
      if cache.contains_key(&bot) {
        n = *cache.get(&bot).unwrap();
      } else {
        n = Day10Solution::find_shelter(&self.parent, bot.0, bot.1);
        cache.insert(*bot, n);
      }
      
      if n > m {
        m = n;
      }
    }

    m as i64
  }
}

impl PartialEq for BoardState {
  fn eq(&self, other: &Self) -> bool {
    self.bot_pos == other.bot_pos
  }
}

impl Eq for BoardState {}

impl<'a> Hash for BoardState {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.bot_pos.hash(state);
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

  fn find_shelter(b: &Board, x: usize, y: usize) -> usize {
    let mut q: LinkedList<(usize, usize, usize)> = LinkedList::new();
    let mut best: HashMap<(usize, usize), i64> = HashMap::new();
    q.push_back((x,y,0));
    best.insert((x, y), 0);

    while !q.is_empty() {
      let head = q.pop_front().unwrap();
      if b.get(head.0, head.1) == Tile::Shelter {
        return head.2;
      }

      for m in vec![(1,0), (0, 1), (-1, 0), (0, -1)] {
        let nx = (head.0 as i64 + m.0) as usize;
        let ny = (head.1 as i64 + m.1) as usize;

        if b.get(nx, ny) == Tile::Wall {
          continue;
        }

        if best.contains_key(&(nx, ny)) && *best.get(&(nx, ny)).unwrap() < head.2 as i64 + 1 {
          continue;
        }

        q.push_back((nx, ny, head.2 + 1));
        best.insert((nx, ny), head.2 as i64 + 1);
      }
    }

    0
  }

  fn broadcast_find_shelter(b: Rc<Board>) -> i64 {
    let mut p: PriorityQueue<BoardState, Reverse<i64>> = PriorityQueue::new();
    let mut s: HashMap<BoardState, i64> = HashMap::new();
    let mut c: HashMap<(usize, usize), usize> = HashMap::new();

    p.push(BoardState::new(b.clone()), Reverse(0));
    s.insert(BoardState::new(b.clone()), 0);

    while !p.is_empty() {
      let head = p.pop().unwrap();
      if s.contains_key(&head.0) && head.0.dist > *s.get(&head.0).unwrap() {
        continue;
      } 

      if head.0.finished() {
        return head.0.dist;
      }

      for m in vec![(1,0), (0, 1), (-1, 0), (0, -1)] {
        let new = head.0.mov(m.0, m.1);

        if s.contains_key(&new) && new.dist >= *s.get(&new).unwrap() {
          continue;
        }

        let h = new.heuristic(&mut c);
        let dist = new.dist;

        s.insert(new.clone(), dist);

        p.remove(&new);
        p.push(new, Reverse(dist + h));
      }
    }

    0
  }
}

impl Solution for Day10Solution {
  fn part1(&self, inp: &str) -> SolutionOutput {
    let boards = Day10Solution::parse(inp);

    let mut res = 1 as i64;
    for board in &boards {
      let mut sum = 0;
      for robot in &board.robots {
        let res = Day10Solution::find_shelter(board, robot.0, robot.1);
        sum += res;
      }

      res *= sum as i64;
    }

    SolutionOutput::I(res)
  }

  fn part2(&self, inp: &str) -> SolutionOutput {
     let boards = Day10Solution::parse(inp);

    let mut res = 1 as i64;
    for board in boards {
      let sol = Day10Solution::broadcast_find_shelter(Rc::from(board));
      res *= sol;
    }

    SolutionOutput::I(res)
  }
}