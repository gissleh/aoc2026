use common::aoc::Run;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, input: &[u8]) {
    let records = r
        .run_parser_alt::<ContainerRecords>("and sort", input)
        .unwrap();

    r.run_part(1, || records.contraptions_gizmos_apparatuses());
    r.run_part(2, || records.thingamabobs_thingamajigs_screws());

    r.add_info(
        "Unique IDs",
        records.histogram.iter().filter(|(_, c)| *c > 0).count(),
    );
    r.add_info_debug("Max Count", records.histogram.last().unwrap());
    r.add_info_debug("Min Count", records.histogram.first().unwrap());
    r.add_info(
        "Records",
        records
            .histogram
            .iter()
            .map(|(_, c)| *c as u32)
            .sum::<u32>(),
    );
}

struct ContainerRecords {
    histogram: Vec<(u16, u8)>,
}

impl ContainerRecords {
    #[inline]
    fn contraptions_gizmos_apparatuses(&self) -> u32 {
        self.histogram
            .iter()
            .rev()
            .take(3)
            .map(|v| v.0 as u32)
            .product()
    }

    #[inline]
    fn thingamabobs_thingamajigs_screws(&self) -> u32 {
        self.histogram.iter().take(3).map(|v| v.0 as u32).product()
    }
}

impl<'i> Parsable<'i> for ContainerRecords {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut histogram = vec![(0u16, 0u8); 1000];
        while let Some(id) = input.unsigned_integer::<usize>() {
            histogram[id].0 = id as u16;
            histogram[id].1 += 1;
            input.expect_byte(b'\n')?;
        }

        histogram.retain(|(_, count)| *count > 0);
        histogram.sort_unstable_by_key(|(_, count)| *count);

        Some(Self { histogram })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &[u8] =
        b"57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(
            ContainerRecords::parse(&mut Parser::new(EXAMPLE_INPUT))
                .unwrap()
                .contraptions_gizmos_apparatuses(),
            186276,
        )
    }

    #[test]
    fn part_2_works_on_example() {
        assert_eq!(
            ContainerRecords::parse(&mut Parser::new(EXAMPLE_INPUT))
                .unwrap()
                .thingamabobs_thingamajigs_screws(),
            193050,
        )
    }
}
