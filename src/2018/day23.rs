use common::aoc::Run;
use common::geo::ManhattanDistance;
use common::graph::{FixedUnweightedGraph, Graph};
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, data: &[u8]) {
    let formation = r.run_parser::<Formation>(data).unwrap();

    r.run_part(1, || formation.hub_reachability_count());
    let graph = r.run_modify_alt("Graph", || formation.overlap_graphs());

    r.add_info("Nanobots", formation.nanobots.len());
    r.add_info(
        "Connections",
        (0..formation.nanobots.len() as u16)
            .map(|i| graph.edges(i).len() as u32)
            .sum::<u32>(),
    );
}

struct Formation {
    nanobots: Vec<Nanobot>,
    hub_index: usize,
}

impl Formation {
    fn hub_reachability_count(&self) -> u32 {
        let hub = &self.nanobots[self.hub_index];
        self.nanobots
            .iter()
            .filter(|n| n.manhattan_distance(&hub) < hub.r)
            .count() as u32
    }

    fn overlap_graphs(&self) -> FixedUnweightedGraph<u16> {
        let mut graph = FixedUnweightedGraph::new(self.nanobots.len());

        for i in 0..self.nanobots.len() {
            let i_u16 = i as u16;
            let nb_i = &self.nanobots[i];
            for j in i + 1..self.nanobots.len() {
                let j_u16 = j as u16;
                if nb_i.can_reach(&self.nanobots[j]) {
                    graph.connect(i_u16, j_u16);
                    graph.connect(j_u16, i_u16);
                }
            }
        }

        graph
    }
}

impl<'i> Parsable<'i> for Formation {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut nanobots = Vec::with_capacity(input.len() / 32);
        let mut max_r = 0;
        let mut hub_index = 0;
        while let Some(nanobot) = input.parse::<Nanobot>() {
            if nanobot.r > max_r {
                hub_index = nanobots.len();
                max_r = nanobot.r;
            }

            nanobots.push(nanobot);
            input.expect_byte(b'\n')?;
        }

        Some(Formation {
            nanobots,
            hub_index,
        })
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct Nanobot {
    pos: (i32, i32, i32),
    r: i32,
}

impl Nanobot {
    #[inline]
    fn can_reach(&self, other: &Nanobot) -> bool {
        self.manhattan_distance(other) < (self.r + other.r)
    }
}

impl ManhattanDistance for Nanobot {
    type Output = i32;

    #[inline]
    fn manhattan_distance(&self, other: &Self) -> Self::Output {
        self.pos.manhattan_distance(&other.pos)
    }
}

impl<'i> Parsable<'i> for Nanobot {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_bytes(b"pos=<")?;
        let x = input.signed_integer()?;
        input.expect_byte(b',')?;
        let y = input.signed_integer()?;
        input.expect_byte(b',')?;
        let z = input.signed_integer()?;
        input.expect_bytes(b">, r=")?;
        let r = input.signed_integer()?;
        Some(Nanobot { pos: (x, y, z), r })
    }
}
