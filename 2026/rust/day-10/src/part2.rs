use crate::part1::{
    distances_from, is_open, parse, positions,
};
use itertools::Itertools;
use miette::miette;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let product: usize = parse(input)?
        .into_iter()
        .map(|region| {
            fewest_broadcasts(region).ok_or_else(|| {
                miette!(
                    "robots cannot all be sheltered in\n{region}"
                )
            })
        })
        .product::<miette::Result<_>>()?;

    Ok(product.to_string())
}

fn fewest_broadcasts(region: &str) -> Option<usize> {
    let cells = region.as_bytes();
    let row_stride = region.find('\n')? + 1;
    let offsets = {
        let down = row_stride as isize;
        [-down, -1, 1, down]
    };
    let shelter_distances =
        nearest_shelter_distances(cells, row_stride);

    let start = positions(cells, b'@');
    let remaining =
        fewest_remaining(&shelter_distances, &start)?;
    let mut fewest_sent =
        HashMap::from([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((
        remaining, remaining, start,
    ))]);

    while let Some(Reverse((estimate, remaining, robots))) =
        queue.pop()
    {
        if remaining == 0 {
            return Some(estimate);
        }
        let sent = estimate - remaining + 1;
        for offset in offsets {
            let moved = broadcast(cells, &robots, offset);
            let is_improvement = fewest_sent
                .get(&moved)
                .is_none_or(|&previous| sent < previous);
            if is_improvement {
                let remaining = fewest_remaining(
                    &shelter_distances,
                    &moved,
                )?;
                fewest_sent.insert(moved.clone(), sent);
                queue.push(Reverse((
                    sent + remaining,
                    remaining,
                    moved,
                )));
            }
        }
    }

    None
}

fn nearest_shelter_distances(
    cells: &[u8],
    row_stride: usize,
) -> Vec<Option<usize>> {
    let per_shelter = positions(cells, b'S')
        .into_iter()
        .map(|shelter| {
            distances_from(cells, row_stride, shelter)
        })
        .collect_vec();

    (0..cells.len())
        .map(|position| {
            per_shelter
                .iter()
                .filter_map(|distances| distances[position])
                .min()
        })
        .collect()
}

fn fewest_remaining(
    shelter_distances: &[Option<usize>],
    robots: &[usize],
) -> Option<usize> {
    robots.iter().try_fold(0, |furthest, &robot| {
        shelter_distances[robot]
            .map(|distance| furthest.max(distance))
    })
}

fn broadcast(
    cells: &[u8],
    sorted_robots: &[usize],
    offset: isize,
) -> Vec<usize> {
    let mut front_to_back = sorted_robots.to_vec();
    if offset > 0 {
        front_to_back.reverse();
    }

    let mut moved = Vec::with_capacity(front_to_back.len());
    for robot in front_to_back {
        let target = robot.wrapping_add_signed(offset);
        let is_free = is_open(cells, target)
            && !moved.contains(&target);
        moved.push(if is_free { target } else { robot });
    }
    moved.sort_unstable();
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::tests::{FIRST, SECOND, THIRD};
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = [FIRST, SECOND, THIRD].join("\n\n");
        assert_eq!("11424", process(&input)?);
        Ok(())
    }

    #[rstest]
    #[case(FIRST, 21)]
    #[case(SECOND, 16)]
    #[case(THIRD, 34)]
    #[case::sheltered_robot_waits(
        "######\n#@#@S#\n#S####\n######",
        2
    )]
    fn test_fewest_broadcasts(
        #[case] region: &str,
        #[case] expected: usize,
    ) {
        assert_eq!(
            Some(expected),
            fewest_broadcasts(region)
        );
    }

    #[rstest]
    #[case(FIRST, "RRRRDLLLLDDDDRRUURRDD")]
    #[case(SECOND, "DDRRRRDDLLDRDRRR")]
    #[case(THIRD, "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD")]
    fn test_example_instructions_reach_shelters(
        #[case] region: &str,
        #[case] instructions: &str,
    ) {
        let cells = region.as_bytes();
        let down = region.find('\n').unwrap() as isize + 1;

        let robots = instructions.chars().fold(
            positions(cells, b'@'),
            |robots, instruction| {
                let offset = match instruction {
                    'U' => -down,
                    'D' => down,
                    'L' => -1,
                    _ => 1,
                };
                broadcast(cells, &robots, offset)
            },
        );

        assert_eq!(positions(cells, b'S'), robots);
    }

    #[rstest]
    #[case::row_moves_together("#@@.#", 1, &[2, 3])]
    #[case::row_moves_together_left("#.@@#", -1, &[1, 2])]
    #[case::stacked_against_wall("#.@@#", 1, &[2, 3])]
    #[case::gap_closes("#@.@#", 1, &[2, 3])]
    fn test_broadcast(
        #[case] row: &str,
        #[case] offset: isize,
        #[case] expected: &[usize],
    ) {
        let cells = row.as_bytes();
        let robots = positions(cells, b'@');
        assert_eq!(
            expected,
            broadcast(cells, &robots, offset)
        );
    }

    #[test]
    fn test_unreachable_shelter_is_an_error() {
        assert!(process("#####\n#@#S#\n#####").is_err());
    }
}
