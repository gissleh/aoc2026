use common::aoc::Run;
use common::parser::{Parsable, Parser};

pub fn main(r: &mut Run, data: &[u8]) {
    let battle = r.run_parser::<Battle<10>>(data).unwrap();

    r.run_part(1, || battle.clone().run().1);
    r.run_part(2, || battle.find_minimal_boost());
}

#[derive(Copy, Clone)]
struct Battle<const N: usize>
where
    [(); N * 2]:,
{
    teams: [Team<N>; 2],
    select_order: [(usize, usize); N * 2],
    attack_order: [(usize, usize); N * 2],
}

impl<const N: usize> Battle<N>
where
    [(); N * 2]:,
{
    fn find_minimal_boost(&self) -> u32 {
        let mut current = 256;
        let mut step = 128;

        while step > 0 {
            let (winner, _) = self.boosted(current).run();
            if winner == 0 {
                current -= step;
                step /= 2;
            } else {
                current += step;
                step /= 2;
            }
        }

        self.boosted(current).run().1
    }

    fn boosted(&self, boost: u32) -> Self {
        let mut copy = *self;
        for unit in copy.teams[0].groups.iter_mut() {
            unit.damage_value += boost;
        }
        copy
    }

    fn run(&mut self) -> (usize, u32) {
        self.refresh_attack_order();
        loop {
            if let Some(res) = self.run_turn() {
                return res;
            }
        }
    }

    #[inline]
    fn refresh_attack_order(&mut self) {
        self.attack_order
            .sort_by_key(|(ti, gi)| u8::MAX - self.teams[*ti].groups[*gi].initiative);
    }

    fn run_turn(&mut self) -> Option<(usize, u32)> {
        #[cfg(test)]
        println!("Round");

        // SELECT PHASE
        self.select_order.sort_by(|(ati, agi), (bti, bgi)| {
            let a = self.teams[*ati].groups[*agi];
            let b = self.teams[*bti].groups[*bgi];
            let aed = a.units * a.damage_value;
            let bed = b.units * b.damage_value;

            bed.cmp(&aed).then_with(|| b.initiative.cmp(&a.initiative))
        });
        #[cfg(test)]
        println!("  select order {:?}", self.select_order);
        let mut selections = [[(N, 0); N]; 2];
        let mut masks = [0u16; 2];
        for (ti, gi) in self.select_order {
            let units = self.teams[ti].groups[gi].units;
            if units == 0 {
                continue;
            }

            let oti = ti ^ 1;

            selections[ti][gi] =
                self.teams[ti].groups[gi].select_target(&self.teams[oti].groups, &mut masks[oti]);

            #[cfg(test)]
            if selections[ti][gi] != (N, 0) {
                println!(
                    "  selections[{ti}][{gi}] = ({}, {})",
                    selections[ti][gi].0,
                    selections[ti][gi].1 * units
                );
            }
        }

        // ATTACK PHASE
        let mut scored_kill = false;
        let mut any_attacked = false;
        for (ti, gi) in self.attack_order {
            let (si, damage) = selections[ti][gi];
            let units = self.teams[ti].groups[gi].units;
            if si == N || units == 0 {
                continue;
            }

            let oti = ti ^ 1;

            let prev_units = self.teams[oti].groups[si].units;
            scored_kill |= self.teams[oti].groups[si].take_damage(damage * units);
            any_attacked |= prev_units != self.teams[oti].groups[si].units;

            #[cfg(test)]
            println!(
                "  killed[{ti}][{gi}] = ({}, {})",
                si,
                prev_units - self.teams[oti].groups[si].units
            );
        }

        // Only check for winners if there were any kills
        if scored_kill {
            if self.teams[0].groups.iter().find(|g| g.units > 0).is_none() {
                return Some((1, self.teams[1].groups.iter().map(|g| g.units).sum()));
            } else if self.teams[1].groups.iter().find(|g| g.units > 0).is_none() {
                return Some((0, self.teams[0].groups.iter().map(|g| g.units).sum()));
            }
        }

        if !any_attacked {
            return Some((2, 0));
        }

        None
    }
}

impl<'i, const N: usize> Parsable<'i> for Battle<N>
where
    [(); N * 2]:,
{
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        input.expect_bytes(b"Immune System:\n")?;
        let team_0: Team<N> = input.parse()?;
        input.expect_bytes(b"\nInfection:\n")?;
        let team_1: Team<N> = input.parse()?;
        let mut attack_order = [(0, 0); N * 2];
        let mut select_order = [(0, 0); N * 2];
        for i in 0..2 {
            let offset = i * N;
            for j in 0..N {
                attack_order[offset + j] = (i, j);
                select_order[offset + j] = (i, j);
            }
        }

        let teams = [team_0, team_1];

        #[cfg(test)]
        println!("attack order {:?}", attack_order);

        Some(Self {
            teams,
            attack_order,
            select_order,
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Team<const N: usize> {
    groups: [Group; N],
}

impl<'i, const N: usize> Parsable<'i> for Team<N> {
    #[inline]
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let mut groups = [Group::default(); N];
        for i in 0..N {
            groups[i] = input.parse()?;
            input.expect_byte(b'\n')?;
        }

        Some(Self { groups })
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
struct Group {
    units: u32,
    hit_points: u32,
    damage_value: u32,
    damage_type: u8,
    immunity_mask: u8,
    weakness_mask: u8,
    initiative: u8,
}

impl Group {
    #[inline]
    fn take_damage(&mut self, damage: u32) -> bool {
        let killed_units = damage / self.hit_points;

        if killed_units >= self.units {
            self.units = 0;
            true
        } else {
            self.units -= killed_units;
            false
        }
    }

    fn select_target<const N: usize>(
        &self,
        enemy_groups: &[Group; N],
        already_selected_mask: &mut u16,
    ) -> (usize, u32) {
        if self.units == 0 {
            return (N, 0);
        }

        let mut best_damage = 0;
        let mut best_target = N;

        for j in 0..N {
            if enemy_groups[j].units == 0 || *already_selected_mask & 1 << j != 0 {
                continue;
            }

            let damage = self.damage_against(&enemy_groups[j]);
            if damage == 0 {
                continue;
            }

            if damage > best_damage {
                best_damage = damage;
                best_target = j;
            } else if damage == best_damage {
                if enemy_groups[j].preferred_target_to(&enemy_groups[best_target]) {
                    best_target = j;
                }
            }
        }

        if best_target != N {
            *already_selected_mask |= 1 << best_target;
        }

        (best_target, best_damage)
    }

    #[inline]
    fn preferred_target_to(&self, teammate: &Self) -> bool {
        let self_ep = self.units * self.damage_value;
        let teammate_ep = teammate.units * teammate.damage_value;
        if self_ep == teammate_ep {
            self.initiative > teammate.initiative
        } else {
            self_ep > teammate_ep
        }
    }

    #[inline]
    fn damage_against(&self, enemy: &Self) -> u32 {
        if enemy.immunity_mask & self.damage_type == self.damage_type {
            0
        } else if enemy.weakness_mask & self.damage_type == self.damage_type {
            self.damage_value * 2
        } else {
            self.damage_value
        }
    }
}

impl<'i> Parsable<'i> for Group {
    fn parse(input: &mut Parser<'i>) -> Option<Self> {
        let units = input.unsigned_integer()?;
        input.expect_bytes(b" units each with ")?;
        let hit_points = input.unsigned_integer()?;
        input.expect_bytes(b" hit points ")?;

        let (weakness_mask, immunity_mask) = if input.expect_byte(b'(').is_some() {
            let mut weakness_mask = 0;
            let mut immunity_mask = 0;

            loop {
                if input.expect_bytes(b"immune to ").is_some() {
                    loop {
                        immunity_mask |= damage_from_word(input.lowercase_word()?);
                        if input.expect_bytes(b", ").is_none() {
                            break;
                        }
                    }
                } else if input.expect_bytes(b"weak to ").is_some() {
                    loop {
                        weakness_mask |= damage_from_word(input.lowercase_word()?);
                        if input.expect_bytes(b", ").is_none() {
                            break;
                        }
                    }
                }

                if input.expect_bytes(b"; ").is_none() {
                    break;
                }
            }
            input.expect_bytes(b") ")?;

            (weakness_mask, immunity_mask)
        } else {
            (0, 0)
        };

        input.expect_bytes(b"with an attack that does ")?;
        let damage_value = input.unsigned_integer()?;
        input.expect_byte(b' ');
        let damage_type = damage_from_word(input.lowercase_word()?);
        input.expect_bytes(b" damage at initiative ")?;
        let initiative = input.unsigned_integer()?;

        Some(Self {
            units,
            hit_points,
            damage_type,
            damage_value,
            initiative,
            immunity_mask,
            weakness_mask,
        })
    }
}

const DMG_RADIATION: u8 = 1u8 << 0;
const DMG_FIRE: u8 = 1u8 << 1;
const DMG_COLD: u8 = 1u8 << 2;
const DMG_BLUDGEONING: u8 = 1u8 << 3;
const DMG_SLASHING: u8 = 1u8 << 4;

#[inline]
fn damage_from_word(word: &[u8]) -> u8 {
    match word {
        b"radiation" => DMG_RADIATION,
        b"fire" => DMG_FIRE,
        b"cold" => DMG_COLD,
        b"bludgeoning" => DMG_BLUDGEONING,
        b"slashing" => DMG_SLASHING,
        _ => unreachable!("{} not recognized", String::from_utf8_lossy(word)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &[u8] = b"Immune System:
17 units each with 5390 hit points (weak to radiation, bludgeoning) with an attack that does 4507 fire damage at initiative 2
989 units each with 1274 hit points (immune to fire; weak to bludgeoning, slashing) with an attack that does 25 slashing damage at initiative 3

Infection:
801 units each with 4706 hit points (weak to radiation) with an attack that does 116 bludgeoning damage at initiative 1
4485 units each with 2961 hit points (immune to radiation; weak to fire, cold) with an attack that does 12 slashing damage at initiative 4
";

    #[test]
    fn part_1_works_on_example() {
        assert_eq!(
            Battle::<2>::parse(&mut Parser::new(EXAMPLE_INPUT))
                .unwrap()
                .run()
                .1,
            5216,
        )
    }

    #[test]
    fn parse_group() {
        assert_eq!(
            Group::parse(&mut Parser::new(b"17 units each with 5390 hit points (weak to radiation, bludgeoning) with an attack that does 4507 fire damage at initiative 2")),
            Some(Group{
                units: 17,
                hit_points: 5390,
                weakness_mask: DMG_RADIATION | DMG_BLUDGEONING,
                immunity_mask: 0,
                damage_value: 4507,
                damage_type: DMG_FIRE,
                initiative: 2,
            })
        );

        assert_eq!(
            Group::parse(&mut Parser::new(b"3574 units each with 12385 hit points (weak to bludgeoning; immune to radiation) with an attack that does 27 radiation damage at initiative 19")),
            Some(Group{
                units: 3574,
                hit_points: 12385,
                weakness_mask: DMG_BLUDGEONING,
                immunity_mask: DMG_RADIATION,
                damage_value: 27,
                damage_type: DMG_RADIATION,
                initiative: 19,
            })
        );

        assert_eq!(
            Group::parse(&mut Parser::new(b"989 units each with 1274 hit points (immune to fire; weak to bludgeoning, slashing) with an attack that does 25 slashing damage at initiative 3")),
            Some(Group{
                units: 989,
                hit_points: 1274,
                weakness_mask: DMG_SLASHING | DMG_BLUDGEONING,
                immunity_mask: DMG_FIRE,
                damage_value: 25,
                damage_type: DMG_SLASHING,
                initiative: 3,
            })
        );
    }
}
