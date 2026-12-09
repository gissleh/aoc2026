use arrayvec::ArrayVec;
use common::aoc::Run;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, input: &[u8]) {
    let lights = r.run_parser::<Lights>(input).unwrap();

    r.run_part(1, || lights.find_center());
    r.run_part(2, || lights.find_2026());

    r.add_info_debug("Corners", lights.corners());
    r.add_info_debug(
        "Width",
        lights.edge_from(lights.first_corner(), false).len(),
    );
    r.add_info_debug(
        "Height",
        lights.edge_from(lights.first_corner(), true).len(),
    );
    r.add_info_debug(
        "Points",
        lights.find_coordinates(
            &lights.edge_from(lights.first_corner(), false),
            [1, 2, 3, 2026],
        ),
    );
}

struct Lights {
    data: Vec<ArrayVec<usize, 4>>,
}

impl Lights {
    fn find_center(&self) -> usize {
        let first_edge = self.edge_from(self.first_corner(), false);
        let middle_index = first_edge.len() / 2;

        // It's a square grid, so use 3 indices to move downward half a grid steps
        let mut up = usize::MAX;
        let mut left = first_edge[middle_index - 1];
        let mut middle = first_edge[middle_index];
        let mut right = first_edge[middle_index + 1];
        for _ in 0..first_edge.len() / 2 {
            let not_down = [up, left, right];
            for neighbor in self.data[middle].iter().copied() {
                if !not_down.contains(&neighbor) {
                    up = middle;
                    middle = neighbor;
                    break;
                }
            }

            for neighbor in self.data[middle].iter().copied() {
                if neighbor == up {
                    continue;
                }
                if self.is_connected(neighbor, left) {
                    left = neighbor;
                } else if self.is_connected(neighbor, right) {
                    right = neighbor;
                }
            }
        }

        middle
    }

    fn find_2026(&self) -> String {
        self.find_target(2026, PUZZLE_COORDS)
    }

    #[inline]
    fn find_target(&self, target: usize, coordinates: [(i32, i32); 3]) -> String {
        let first_edge = self.edge_from(self.first_corner(), false);
        let mut coords = self.find_coordinates(&first_edge, [1, 2, 3, target]);
        let center = (first_edge.len() / 2) as i32;

        'search_loop: for _ in 0..4 {
            let flipped_x = coords.map(|c| flip_coord_x(c, center));
            let flipped_y = coords.map(|c| flip_coord_y(c, center));
            let flipped_xy = flipped_x.map(|c| flip_coord_y(c, center));

            for variant in [coords, flipped_x, flipped_y, flipped_xy] {
                if lines_up(&variant[..3], &coordinates) {
                    coords = variant;
                    break 'search_loop;
                }
            }

            coords = coords.map(|c| rotate_coord(c, center))
        }

        let offset_x = coordinates[0].0 - coords[0].0;
        let offset_y = coordinates[0].1 - coords[0].1;

        format!("{},{}", coords[3].0 + offset_x, coords[3].1 + offset_y)
    }

    fn find_coordinates(&self, top_edge: &[usize], points: [usize; 4]) -> [(i32, i32); 4] {
        let mut res = [(0, 0); 4];
        let mut found = 0;
        let last_x = top_edge.len() - 2;

        for i in 0..4 {
            if points[i] == top_edge[0] {
                res[i] = (0, 0);
                found += 1;
            }
        }

        for x in 1..top_edge.len() - 1 {
            let mut up = usize::MAX;
            let mut left = top_edge[x - 1];
            let mut middle = top_edge[x];
            let mut right = top_edge[x + 1];

            if x == last_x {
                for i in 0..4 {
                    if points[i] == right {
                        res[i] = (x as i32 + 1, 0);
                        found += 1;
                    }
                }
            }

            for y in 1..top_edge.len() {
                let not_down = [up, left, right];
                for neighbor in self.data[middle].iter().copied() {
                    if !not_down.contains(&neighbor) {
                        up = middle;
                        middle = neighbor;
                        break;
                    }
                }

                for neighbor in self.data[middle].iter().copied() {
                    if neighbor == up {
                        continue;
                    }
                    if self.is_connected(neighbor, left) {
                        left = neighbor;
                    } else if self.is_connected(neighbor, right) {
                        right = neighbor;
                    }
                }

                for i in 0..4 {
                    if points[i] == middle {
                        res[i] = (x as i32, y as i32);
                        found += 1;
                    }
                }

                if x == 1 {
                    for i in 0..4 {
                        if points[i] == left {
                            res[i] = (0, y as i32);
                            found += 1;
                        }
                    }
                }
                if x == last_x {
                    for i in 0..4 {
                        if points[i] == right {
                            res[i] = (x as i32 + 1, y as i32);
                            found += 1;
                        }
                    }
                }
            }

            if found == 4 {
                break;
            }
        }

        #[cfg(test)]
        assert_eq!(found, 4);

        res
    }

    fn first_corner(&self) -> usize {
        for i in 0..self.data.len() {
            if self.data[i].len() == 2 {
                return i;
            }
        }

        panic!("no corner")
    }

    #[inline]
    fn is_connected(&self, a: usize, b: usize) -> bool {
        self.data[a].contains(&b)
    }

    fn edge_from(&self, mut current: usize, mut second: bool) -> Vec<usize> {
        let mut res = Vec::with_capacity(32);
        res.push(current);

        for neighbor in self.data[current].iter().copied() {
            if self.data[neighbor].len() == 3 {
                if second {
                    second = false;
                    continue;
                }

                res.push(neighbor);
                current = neighbor;
                break;
            }
        }

        while res.len() < 2 || self.data[current].len() == 3 {
            let last = res[res.len() - 2];

            for neighbor in self.data[current].iter().copied() {
                if neighbor != last && self.data[neighbor].len() != 4 {
                    res.push(neighbor);
                    current = neighbor;
                    break;
                }
            }
        }

        res
    }

    fn corners(&self) -> [usize; 4] {
        let mut curr = 0;
        let mut res = [0; 4];
        for i in 0..self.data.len() {
            if self.data[i].len() == 2 {
                res[curr] = i;
                curr += 1;
            }
        }

        res
    }
}

impl<'i> Parsable<'i> for Lights {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut data = vec![ArrayVec::new(); 2048];

        while let Some(index) = input.unsigned_integer::<usize>() {
            input.expect_byte(b'-')?;

            while let Some(adjacent) = input.unsigned_integer::<usize>() {
                data[index].push(adjacent);
                data[adjacent].push(index);
                input.expect_byte(b',');
            }

            input.expect_byte(b'\n')?;
        }

        Some(Self { data })
    }
}

const PUZZLE_COORDS: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];

fn lines_up(a: &[(i32, i32)], b: &[(i32, i32)]) -> bool {
    for i in 1..a.len() {
        let p = i - 1;
        if b[i].0 - b[p].0 != a[i].0 - a[p].0 || b[i].1 - b[p].1 != a[i].1 - a[p].1 {
            return false;
        }
    }

    true
}

#[inline]
fn rotate_coord((x, y): (i32, i32), center: i32) -> (i32, i32) {
    (center + (y - center), center + (-(x - center)))
}

#[inline]
fn flip_coord_x((x, y): (i32, i32), center: i32) -> (i32, i32) {
    (
        if x > center {
            center - (x - center)
        } else {
            center + (center - x)
        },
        y,
    )
}

#[inline]
fn flip_coord_y((x, y): (i32, i32), center: i32) -> (i32, i32) {
    (
        x,
        if y > center {
            center - (y - center)
        } else {
            center + (center - y)
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &[u8] = b"7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
    const TEST_COORDS: [(i32, i32); 3] = [(11, 20), (10, 22), (12, 20)];

    #[test]
    fn part_1_works_on_example() {
        let lights = Parser::new(EXAMPLE).parse::<Lights>().unwrap();
        assert_eq!(lights.find_center(), 6);
    }

    #[test]
    fn part_2_works_on_example() {
        let lights = Parser::new(EXAMPLE).parse::<Lights>().unwrap();
        assert_eq!(lights.find_target(7, TEST_COORDS), "12,22".to_owned());
    }
}
