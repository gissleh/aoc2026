use common::aoc::Run;

pub fn main(r: &mut Run, input: &[u8]) {
    let program = r.run_parse_raw(input, parse_program).unwrap();

    r.run_part(1, || part_1(&program));
    r.run_part(2, || part_2(&program));

    r.add_info("Program length", program.len());
}

fn parse_program(data: &[u8]) -> Option<Vec<u32>> {
    const LUT: &[u32; 256] = &[
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, B, 0, 0, 0, 0, G, 0, 0, 0, 0, 0, 0, 0, O, 0, 0, R, 0, 0, 0, V, 0,
        0, Y, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];

    Some(
        data.trim_suffix(b"\n")
            .iter()
            .map(|index| LUT[*index as usize])
            .collect(),
    )
}

fn part_1(program: &[u32]) -> u32 {
    let mut pos = 0;
    let mut current_color = R;
    for next_color in program.iter() {
        pos += distance(current_color, *next_color);
        current_color = *next_color;
    }

    pos
}

fn part_2(program: &[u32]) -> u32 {
    let mut counts = [0u32; COLOR_COUNT as usize];
    for color in program {
        counts[*color as usize] += 1;
    }

    let mut pos = 0;
    loop {
        let current_color = pos % COLOR_COUNT;
        pos += COLOR_COUNT * counts[current_color as usize];
        counts[current_color as usize] = 0;

        let mut best_distance = 0;
        let mut best_color = current_color;
        for next_color in 0..COLOR_COUNT {
            if counts[next_color as usize] == 0 {
                continue;
            }

            let distance = distance(current_color, next_color);
            if distance > best_distance {
                best_color = next_color;
                best_distance = distance;
            }
        }

        if best_distance == 0 {
            break;
        }

        counts[best_color as usize] -= 1;
        pos += best_distance;
    }

    pos
}

#[inline]
fn distance(current_color: u32, next_color: u32) -> u32 {
    if next_color > current_color {
        next_color - current_color
    } else {
        COLOR_COUNT - (current_color - next_color)
    }
}

const R: u32 = 0;
const O: u32 = 1;
const Y: u32 = 2;
const G: u32 = 3;
const B: u32 = 4;
const V: u32 = 5;

const COLOR_COUNT: u32 = 6;

#[cfg(test)]
mod tests {
    use super::*;

    fn p(data: &[u8]) -> Vec<u32> {
        parse_program(data).unwrap()
    }

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(part_1(&p(b"roygbv")), 11);
        assert_eq!(part_1(&p(b"vbgyor")), 30);
        assert_eq!(part_1(&p(b"vvvvvv")), 35);
    }

    #[test]
    fn part_2_works_on_example() {
        assert_eq!(part_2(&p(b"vrvbvg")), 33);
        assert_eq!(part_2(&p(b"groovyyoyo")), 55);
        assert_eq!(part_2(&p(b"roygbvroygbvroygbv")), 103);
    }
}
