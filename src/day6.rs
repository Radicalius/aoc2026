use crate::{Solution, SolutionOutput};

struct LightGraphNode {
  id: usize,
  edges: Vec<usize>,
  unsatisfied: Vec<usize>,
  x: usize,
  y: usize
}

impl LightGraphNode {
  fn connect(&mut self, other: usize) {
    if !self.edges.contains(&other) {
      self.edges.push(other);
      self.unsatisfied.push(other);
    }
  }

  fn satisfy(&mut self, other: usize) {
    self.unsatisfied.retain(|&x| x != other);
  }
}

struct LightGraph {
  nodes: Vec<LightGraphNode>
}

impl LightGraph {
  fn connect(&mut self, a: usize, b: usize) {
    let highest = a.max(b);
    let cur_len = self.nodes.len();
    if highest >= cur_len {
      for i in cur_len..(highest+1) {
        self.nodes.push(LightGraphNode { id: i, edges: vec![], unsatisfied: vec![], x: 0, y: 0 });
      }
    }

    self.nodes[a].connect(b);
    self.nodes[b].connect(a);
  }

  fn satisfy(&mut self, a: usize, b: usize) {
    self.nodes[a].satisfy(b);
    self.nodes[b].satisfy(a);
  }

  fn degree(&self, a: usize) -> usize {
    self.nodes[a].edges.len()
  }

  fn adjacent(&self, a: usize) -> &Vec<usize> {
    &self.nodes[a].edges
  }

  fn unsatisfied(&self, a: usize) -> &Vec<usize> {
    &self.nodes[a].unsatisfied
  }

  fn set_coords(&mut self, a: usize, x: usize, y: usize) {
    self.nodes[a].x = x;
    self.nodes[a].y = y;
  }

  fn clear(&mut self) {
    for node in &mut self.nodes {
      node.unsatisfied = node.edges.clone();
    }
  }
}

pub struct Day6Solution {}

impl Day6Solution {
  fn parse(inp: &str) -> LightGraph {
    let mut res = LightGraph{ nodes: vec![] };

    for line in inp.split("\n") {
      if line.len() == 0 {
        continue;
      }

      let parts = line.split("-").collect::<Vec<&str>>();
      if parts.len() < 2 {
        println!("skipping malformed line: {}", line);
        continue;
      }

      let node_a = match parts[0].parse::<usize>() {
        Ok(a2) => a2,
        Err(e) => {
          println!("error parsing int in line: {}; {:#?}", line, e);
          continue;
        }
      };

      for nb in parts[1].split(",") {
        let node_b = match nb.parse::<usize>() {
          Ok(b) => b,
          Err(e) => {
            println!("error parsing int in line: {}; {:#?}", line, e);
            continue;
          }
        };

        res.connect(node_a, node_b);
      }
    }

    res
  }

  fn build_grid(graph: &mut LightGraph, upper_corner: usize, flip: bool) -> Vec<Vec<usize>> {
    let mut grid: Vec<Vec<usize>> = vec![];
    let mut first_row: Vec<usize> = vec![];

    let mut corner: usize = 0;
    let mut attempts = upper_corner;
    for node in &graph.nodes {
      if node.edges.len() == 2 {
        if attempts > 0 {
          attempts -= 1;
          continue;
        }

        corner = node.id;
        break;
      }
    }

    first_row.push(corner);

    let mut first = graph.adjacent(corner)[0];
    if flip {
      first = graph.adjacent(corner)[1];
    }

    first_row.push(first);

    graph.satisfy(corner,first);
    graph.set_coords(corner, 0, 0);
    graph.set_coords(first, 1, 0);

    let mut cur = first_row[1];
    while graph.degree(cur) != 2 {
      let mut cand: usize = 0;
      for edge in graph.unsatisfied(cur) {
        if graph.degree(*edge) <= 3 {
          cand = *edge;
          break;
        }
      }

      first_row.push(cand);
      graph.satisfy(cur, cand);
      graph.set_coords(cand, first_row.len() - 1, 0);
      
      cur = cand;
    }

    grid.push(first_row);

    let mut last_row = &grid[0];
    while graph.unsatisfied(last_row[0]).len() > 0 {
      let mut next_row: Vec<usize> = vec![];
      for elem in last_row {
        let cand = graph.unsatisfied(*elem)[0];

        graph.satisfy(cand, *elem);
        if next_row.len() > 0 {
          graph.satisfy(cand, next_row[next_row.len() - 1]);
        }
        graph.set_coords(cand, next_row.len(), grid.len());

        next_row.push(cand);
      }

      grid.push(next_row);
      last_row = &grid[grid.len() - 1];
    }

    grid
  }
}

impl<'a> Solution<'a> for Day6Solution {
  fn part1(&self, inp: &str) -> SolutionOutput<'a> {
    let mut graph = Day6Solution::parse(inp);
    let grid = Day6Solution::build_grid(&mut graph, 0, false);

    SolutionOutput::I(grid[grid.len() / 2][grid.len() / 2] as i64)
  }
  
  fn part2(&self, inp: &str) -> SolutionOutput<'a> {
    let r_one_x = 47;
    let r_one_y = 30;
    let r_two_x = 29;
    let r_two_y = 59;
    let r_three_x = 56;
    let r_three_y = 35;

    let mut graph = Day6Solution::parse(inp);

    if graph.nodes.len() < 2027 {
      return SolutionOutput::Coord((0, 0));
    }

    for corner in 0..4 {
      for flip in 0..2 {
        Day6Solution::build_grid(&mut graph, corner, flip == 1);

        let one_x = graph.nodes[1].x;
        let one_y = graph.nodes[1].y;
        let two_x = graph.nodes[2].x;
        let two_y = graph.nodes[2].y;
        let three_x = graph.nodes[3].x;
        let three_y = graph.nodes[3].y;
        let _2026_x = graph.nodes[2026].x;
        let _2026_y = graph.nodes[2026].y;

        let one_to_two_offset_match = one_x as i64 - two_x as i64 == r_one_x - r_two_x && one_y as i64 - two_y as i64 == r_one_y - r_two_y;
        let one_to_three_offset_match = one_x as i64 - three_x as i64 == r_one_x - r_three_x && one_y as i64 - three_y as i64 == r_one_y - r_three_y ;
        let two_to_three_offset_match = two_x as i64 - three_x as i64 == r_two_x - r_three_x && two_y as i64 - three_y as i64 == r_two_y - r_three_y;

        let _2026_rx = r_one_x + (_2026_x as i64 - one_x as i64); 
        let _2026_ry = r_one_y  + (_2026_y as i64 - one_y as i64);

        if one_to_two_offset_match && one_to_three_offset_match && two_to_three_offset_match {
          return SolutionOutput::Coord((_2026_rx, _2026_ry));
        }

        graph.clear();

      }
    }

    return SolutionOutput::Coord((0, 0));
  }
}