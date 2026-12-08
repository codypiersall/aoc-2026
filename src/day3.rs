use std::fs::read_to_string;

use std::cmp::min;

#[derive(PartialEq, Eq)]
struct Point {
    y: isize,
    x: isize,
}
impl Point {
    fn new(y: isize, x: isize) -> Point {
        Point { y: y, x: x }
    }
}
struct UPoint {
    y: usize,
    x: usize,
}
impl UPoint {
    fn new(point: &Point) -> UPoint {
        UPoint {
            y: point.y as usize,
            x: point.x as usize,
        }
    }
}
pub fn day3() {
    let str = read_to_string("input/day3.txt").unwrap();
    let tree = b'#';
    let lines: Vec<Vec<bool>> = str
        .lines()
        .map(|x| {
            x.as_bytes()
                .into_iter()
                .map(|b| if *b == tree { true } else { false })
                .collect()
        })
        .collect();
    // test every possible combo for squares, starting in top-left corner, down to bottom-right
    // corner
    let mut numsquares = 0;
    for top in 0..lines.len() {
        for left in 0..lines[0].len() {
            if !lines[top][left] {
                continue;
            }
            let maxoffset = min(lines.len() - top, lines[0].len() - left);
            for offset in 1..maxoffset {
                let right = left + offset;
                let bottom = top + offset;
                if lines[top][right] && lines[bottom][right] && lines[bottom][left] {
                    numsquares += 1;
                }
            }
        }
    }
    println!("Day 3 part 1: {numsquares}");

    let mut numrotsquares = 0;
    let ny = lines.len();
    let nx = lines[0].len();
    for y0 in 0..ny {
        for x0 in 0..nx {
            if !lines[y0][x0] {
                continue;
            }
            let p0 = Point {
                y: y0 as _,
                x: x0 as _,
            };
            for yoff in 0..((ny - y0) as isize) {
                for xoff in 1..((nx - x0) as isize) {
                    let p1 = Point::new(p0.y + yoff, p0.x + xoff);
                    let p2 = Point::new(p1.y + xoff, p1.x - yoff);
                    let p3 = Point::new(p2.y - yoff, p2.x - xoff);
                    let p4 = Point::new(p3.y - xoff, p3.x + yoff);
                    assert!(p0 == p4);
                    let points = [&p1, &p2, &p3, &p4];
                    if points
                        .iter()
                        .any(|p| p.x < 0 || p.y < 0 || p.x >= nx as isize || p.y >= ny as isize)
                    {
                        // we're outside the grid
                        continue;
                    }
                    let p1 = UPoint::new(&p1);
                    let p2 = UPoint::new(&p2);
                    let p3 = UPoint::new(&p3);
                    if lines[p1.y][p1.x] && lines[p2.y][p2.x] && lines[p3.y][p3.x] {
                        numrotsquares += 1;
                    }
                }
            }
        }
    }
    println!("Day 3 part 2: {numrotsquares}");
}
