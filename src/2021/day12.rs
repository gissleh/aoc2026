use common::aoc::Run;
use common::graph::KeyGraph;
use common::parser::Parser;
use common::search::SearchOrder;
use common::search::dfs::DFS;
use fxhash::FxHashMap;

pub fn main(r: &mut Run, data: &[u8]) {
    let graph = r.run_parse(data, parse).unwrap();
    r.run_part(1, || part_1(&graph));
    r.run_part_alt(1, "DP", || part_1_dp(&graph));
    r.run_part(2, || part_2(&graph));
    r.run_part_alt(2, "DP", || part_2_dp(&graph));
}

fn part_1(graph: &KeyGraph<&[u8], u8, ()>) -> u32 {
    let start = graph.find(b"start".as_slice()).unwrap();
    let end = graph.find(b"end".as_slice()).unwrap();
    let mut search = DFS::with_capacity(512);

    search.push((start, 1u16 << start));

    let mut small_cave_mask = 0u16;
    for i in 0..graph.len() as u8 {
        if graph.key(i)[0].is_ascii_lowercase() {
            small_cave_mask |= 1 << i;
        }
    }

    let mut count = 0;
    while let Some((current, seen_mask)) = search.pop() {
        if current == end {
            count += 1;
            continue;
        }

        for edge in graph.edges(current) {
            let next_bit = 1 << edge;
            let next_seen_mask = seen_mask | next_bit;
            if next_seen_mask == seen_mask && small_cave_mask & next_bit == next_bit {
                continue;
            }

            search.push((*edge, next_seen_mask));
        }
    }

    count
}

fn part_1_dp(graph: &KeyGraph<&[u8], u8, ()>) -> u32 {
    let start = graph.find(b"start".as_slice()).unwrap();
    let end = graph.find(b"end".as_slice()).unwrap();
    let mut cache = FxHashMap::with_capacity_and_hasher(512, Default::default());
    let mut small_cave_mask = 0u16;
    for i in 0..graph.len() as u8 {
        if graph.key(i)[0].is_ascii_lowercase() {
            small_cave_mask |= 1 << i;
        }
    }

    part_1_dp_step(
        graph,
        start,
        start,
        end,
        1 << start,
        small_cave_mask,
        &mut cache,
    )
}

fn part_1_dp_step(
    graph: &KeyGraph<&[u8], u8, ()>,
    current: u8,
    start: u8,
    end: u8,
    seen_mask: u16,
    small_cave_mask: u16,
    cache: &mut FxHashMap<(u8, u16), u32>,
) -> u32 {
    if current == end {
        return 1;
    }

    if let Some(res) = cache.get(&(current, seen_mask)) {
        return *res;
    }

    let mut total = 0;
    for edge in graph.edges(current) {
        let next_bit = 1 << edge;
        let next_seen_mask = seen_mask | next_bit;

        if next_seen_mask == seen_mask && small_cave_mask & next_bit == next_bit {
            continue;
        }

        total += part_1_dp_step(
            graph,
            *edge,
            start,
            end,
            next_seen_mask,
            small_cave_mask,
            cache,
        );
    }

    cache.insert((current, seen_mask), total);

    total
}

fn part_2(graph: &KeyGraph<&[u8], u8, ()>) -> u32 {
    const TWICE_VISIT: u16 = 1u16 << 15;

    let start = graph.find(b"start".as_slice()).unwrap();
    let end = graph.find(b"end".as_slice()).unwrap();
    let mut search = DFS::with_capacity(512);

    search.push((start, 1u16 << start));

    let mut small_cave_mask = 0u16;
    for i in 0..graph.len() as u8 {
        if graph.key(i)[0].is_ascii_lowercase() {
            small_cave_mask |= 1 << i;
        }
    }

    let mut count = 0;
    while let Some((current, seen_mask)) = search.pop() {
        if current == end {
            count += 1;
            continue;
        }

        for edge in graph.edges(current) {
            let next_bit = 1 << edge;
            let next_seen_mask = seen_mask | next_bit;

            if next_seen_mask == seen_mask && small_cave_mask & next_bit == next_bit {
                if seen_mask & TWICE_VISIT == 0 && *edge != start {
                    search.push((*edge, next_seen_mask | TWICE_VISIT));
                }

                continue;
            }

            search.push((*edge, next_seen_mask));
        }
    }

    count
}

fn part_2_dp(graph: &KeyGraph<&[u8], u8, ()>) -> u32 {
    let start = graph.find(b"start".as_slice()).unwrap();
    let end = graph.find(b"end".as_slice()).unwrap();
    let mut cache = FxHashMap::with_capacity_and_hasher(1024, Default::default());

    let mut small_cave_mask = 0u16;
    for i in 0..graph.len() as u8 {
        if graph.key(i)[0].is_ascii_lowercase() {
            small_cave_mask |= 1 << i;
        }
    }

    part_2_dp_step(
        graph,
        start,
        start,
        end,
        1 << start,
        small_cave_mask,
        &mut cache,
    )
}

fn part_2_dp_step(
    graph: &KeyGraph<&[u8], u8, ()>,
    current: u8,
    start: u8,
    end: u8,
    seen_mask: u16,
    small_cave_mask: u16,
    cache: &mut FxHashMap<(u16, u16), u32>,
) -> u32 {
    const TWICE_VISIT: u16 = 1u16 << 15;

    if current == end {
        return 1;
    }

    if let Some(res) = cache.get(&(current as u16, seen_mask)) {
        return *res;
    }

    let mut total = 0;
    for edge in graph.edges(current) {
        let next_bit = 1 << edge;
        let next_seen_mask = seen_mask | next_bit;

        if next_seen_mask == seen_mask && small_cave_mask & next_bit == next_bit {
            if seen_mask & TWICE_VISIT == 0 && *edge != start {
                total += part_2_dp_step(
                    graph,
                    *edge,
                    start,
                    end,
                    next_seen_mask | TWICE_VISIT,
                    small_cave_mask,
                    cache,
                );
            }
            continue;
        }

        total += part_2_dp_step(
            graph,
            *edge,
            start,
            end,
            next_seen_mask,
            small_cave_mask,
            cache,
        );
    }

    cache.insert((current as u16, seen_mask), total);

    total
}

fn parse(mut parser: Parser<'_>) -> Option<KeyGraph<&[u8], u8, ()>> {
    let mut graph = KeyGraph::with_capacity(16);

    while !parser.is_empty() {
        let left = parser.word()?;
        parser.expect_byte(b'-')?;
        let right = parser.word()?;
        parser.expect_byte(b'\n')?;

        let left = graph.ensure(left);
        let right = graph.ensure(right);

        graph.connect(left, right, ());
        graph.connect(right, left, ());
    }

    Some(graph)
}
