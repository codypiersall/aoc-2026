use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::read_to_string;
use std::ops::{Index, IndexMut};

// implicitly stores connections
#[derive(Hash, Eq, Debug, PartialEq)]
struct Node {
    id: i32,
    is_corner: bool,
}

impl Node {
    fn new(id: i32, is_corner: bool) -> Node {
        Node {
            id: id,
            is_corner: is_corner,
        }
    }
}

#[derive(Debug, Clone)]
struct Arr2D<T> {
    vec: Vec<T>,
    shape: (usize, usize),
}

impl<T: Clone+ PartialEq+Copy> Arr2D<T> {
    fn new(vec: Vec<T>, shape: (usize, usize)) -> Self {
        Self {vec: vec, shape: shape}
    }
    fn empty(shape: (usize, usize), value: T) -> Self {
        let v = vec![value; shape.1 * shape.0];
        Self {
            vec: v,
            shape: shape,
        }
    }
    fn find(&self, value: T) -> Option<(i32, i32)> {
        for x in 0..self.shape.0 {
            for y in 0..self.shape.1 {
                if value == self[(x, y)] {
                    return Some((x as i32, y as i32));
                }
            }
        }
        None
    }
    fn transpose(&self) -> Arr2D<T> {
        let mut ret = Self::new(self.vec.clone(), self.shape);
        for x in 0..self.shape.0 {
            for y in 0..self.shape.1 {
                ret[(x, y)] = self[(y, x)];
            }
        }
        ret
    }
    /// flip left, right in place
    fn fliplr(&mut self) {
        let nx = self.shape.0;
        let ny = self.shape.1;
        for y in 0..ny {
            for x in 0..(nx / 2) {
                let i1 = self[(x, y)];
                let i2 = self[(nx - x - 1, y)];
                self[(x, y)] = i2;
                self[(nx- x - 1, y)] = i1;
            }
        }
    }
    fn rotate(&self) -> Arr2D<T> {
        let mut newgrid = self.transpose();
        newgrid.fliplr();
        newgrid
    }
}

impl<T> Index<(usize, usize)> for Arr2D<T> {
    type Output = T;
    fn index(&self, index: (usize, usize)) -> &T {
        &self.vec[index.0 * self.shape.1 + index.1]
    }
}

impl<T> IndexMut<(usize, usize)> for Arr2D<T> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut T {
        &mut self.vec[index.0 * self.shape.1 + index.1]
    }
}

impl<T: fmt::Display> fmt::Display for Arr2D<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in (0..self.shape.1).rev() {
            for x in 0..self.shape.0 {
                write!(f, "{:4} ", self[(x, y)])?
            }
            write!(f, "\n")?
        }
        Ok(())
    }
}

fn layout_grid(nodes: &HashMap<i32, HashSet<i32>>, rings: &Vec<HashSet<Node>>) -> Arr2D<i32> {
    let shape = (nodes.len() as f32).sqrt().round() as i32;
    let mut grid = Arr2D::<i32>::empty((shape as _, shape as _), 0);
    let mut seen: HashSet<i32> = HashSet::new();
    let outermost: &HashSet<Node> = &rings[0];

    // arbitrarily decide that the bottom left is the first corner we find
    let bottom_left = outermost.iter().find(|x| x.is_corner).unwrap().id;
    // let bottom_left = 753u32;
    grid[(0, 0)] = bottom_left;
    seen.insert(bottom_left);

    // now get a neighbor
    let mut adjacent = *nodes[&bottom_left].iter().next().unwrap();
    // let mut adjacent = 564u32;

    grid[(1, 0)] = adjacent;
    seen.insert(adjacent);
    for i in 2..grid.shape.0 {
        let next = nodes[&adjacent]
            .iter()
            .find(|x| {
                if seen.contains(x) {
                    false
                } else if nodes[x].len() == 4 {
                    false
                } else {
                    true
                }
            })
            .unwrap();
        grid[(i, 0)] = *next;
        seen.insert(*next);
        adjacent = *next;
    }

    // now we have the bottom row. We can iteratively walk up it
    for y in 0..grid.shape.1 - 1 {
        for x in 0..grid.shape.0 {
            let id = grid[(x, y)];
            let next = *nodes[&id].iter().find(|x| !seen.contains(x)).unwrap();
            grid[(x, y + 1)] = next;
            seen.insert(next);
        }
    }

    grid
}

fn next_segment(
    unprocessed: &mut HashMap<i32, HashSet<i32>>,
    processed: &mut HashSet<i32>,
) -> HashSet<Node> {
    let mut seg: HashSet<Node> = HashSet::new();
    for (k, v) in unprocessed.iter() {
        // unprocessed nodes connected to k
        let n_unprocessed_connections = v
            .iter()
            .filter(|node| unprocessed.contains_key(node))
            .count();
        let n_processed_connections = v.iter().filter(|node| processed.contains(node)).count();

        match (n_processed_connections, n_unprocessed_connections) {
            // somewhere in the middle, ignore.
            (0, 4) => {}
            // outermost ring, corner
            (0, 2) => {
                seg.insert(Node::new(*k, true));
            }
            // outermost ring, edge
            (0, 3) => {
                seg.insert(Node::new(*k, false));
            }
            // inner ring, corner
            (2, 2) => {
                seg.insert(Node::new(*k, true));
            }
            // inner ring, edge
            (1, 3) => {
                seg.insert(Node::new(*k, false));
            }
            // dead center; I guess that counts as corner
            (4, 0) => {
                seg.insert(Node::new(*k, true));
            }
            _ => {
                panic!("We goofed up!");
            }
        };
    }
    seg.iter().for_each(|x| {
        unprocessed.remove(&x.id);
        processed.insert(x.id);
    });
    seg
}

fn rings(nodes: &HashMap<i32, HashSet<i32>>) -> Vec<HashSet<Node>> {
    let mut unprocessed = nodes.clone();
    let mut processed: HashSet<i32> = HashSet::new();
    let mut segs: Vec<HashSet<Node>> = Vec::new();

    // each step through this loop we get one more segment out
    while unprocessed.len() > 0 {
        let seg = next_segment(&mut unprocessed, &mut processed);
        segs.push(seg);
    }
    segs
}

fn test_grid(grid: &Arr2D<i32>) -> Option<(i32, i32)> {
    // id 1 is located at 47, 30
    // id 2 is located at 29, 59
    // id 3 is located at 56, 35
    // where is id 2026?
    _ = grid;

    let (x1, y1) = grid.find(1).unwrap();
    let xoff = 47 - x1;
    let yoff = 30 - y1;
    assert!((x1+xoff, y1+yoff) == (47, 30));
    let (x2, y2) = grid.find(2).unwrap();
    if !(x2 == 29 - xoff && y2 == 59 - yoff) {
        return None
    }
    let (x3, y3) = grid.find(3).unwrap();
    if !(x3 == 56 - xoff && y3 == 35 - yoff) {
        return None
    }
    let (x2026, y2026) = grid.find(2026).unwrap();
    Some((x2026 + xoff, y2026 + yoff))
}

pub fn day6() {
    let s = read_to_string("input/day6.txt").unwrap();
    // map from node to their connections
    let mut nodes: HashMap<i32, HashSet<i32>> = HashMap::new();
    s.trim().lines().for_each(|x| {
        let (k, vs) = x.split_once("-").unwrap();
        let node: i32 = k.parse().unwrap();
        let connections: HashSet<i32> = vs.split(",").map(|v| v.parse().unwrap()).collect();
        assert!(!connections.contains(&node));
        connections.iter().for_each(|val| match nodes.entry(*val) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().insert(node);
            }
            Entry::Vacant(entry) => {
                entry.insert([node].into());
            }
        });
        match nodes.entry(node) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().extend(connections);
            }
            Entry::Vacant(entry) => {
                entry.insert(connections);
            }
        }
    });
    let r = rings(&nodes);
    assert!(r.len() > 1);
    let center: &HashSet<Node> = &r.get(r.len() - 1).unwrap();
    let node = center.iter().next().unwrap();
    println!("Day 6 part 1: {:}", node.id);
    // part 2
    // answer: 41,53
    let grid = layout_grid(&nodes, &r);

    // there are 8 possible solutions to this problem
    let mut grid_for_testing = grid.clone();
    for i in 0..8 {
        if let Some(solution) = test_grid(&grid_for_testing) {
            println!("Day 6 part 2: {solution:?}" );
            return
        }
        grid_for_testing = grid_for_testing.rotate();
        if i == 3 {
            grid_for_testing = grid_for_testing.transpose();
        }
    }
    panic!("We goofed up and didn't solve the grid!");
}
