use itertools::Itertools;
use miette::miette;
use nom::{
    Finish, IResult, Parser,
    bytes::complete::is_a,
    character::complete::{line_ending, multispace0},
    combinator::{all_consuming, recognize},
    error::Error,
    multi::separated_list1,
    sequence::terminated,
};
use std::collections::{HashMap, VecDeque};

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let product: usize = parse(input)?
        .into_iter()
        .map(|region| {
            fewest_instructions(region).ok_or_else(|| {
                miette!(
                    "robots cannot all be sheltered in\n{region}"
                )
            })
        })
        .product::<miette::Result<_>>()?;

    Ok(product.to_string())
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Vec<&str>> {
    all_consuming(terminated(
        separated_list1((line_ending, line_ending), region),
        multispace0,
    ))
    .parse(input)
    .finish()
    .map(|(_, parsed)| parsed)
    .map_err(|error: Error<&str>| {
        miette!(
            "can't parse {:?}",
            error.input.lines().next().unwrap_or_default()
        )
    })
}

fn region(input: &str) -> IResult<&str, &str> {
    recognize(separated_list1(
        line_ending,
        is_a("#.@S"),
    ))
    .parse(input)
}

pub(crate) fn fewest_instructions(
    region: &str,
) -> Option<usize> {
    let cells = region.as_bytes();
    let row_stride = region.find('\n')? + 1;
    let shelters = positions(cells, b'S');

    let distances = positions(cells, b'@')
        .into_iter()
        .map(|robot| {
            distances_from(cells, row_stride, robot)
        })
        .map(|steps| {
            shelters
                .iter()
                .map(|&shelter| steps[shelter])
                .collect()
        })
        .collect_vec();

    cheapest_assignment(&distances)
}

pub(crate) fn positions(
    cells: &[u8],
    wanted: u8,
) -> Vec<usize> {
    cells.iter().positions(|&cell| cell == wanted).collect()
}

pub(crate) fn distances_from(
    cells: &[u8],
    row_stride: usize,
    start: usize,
) -> Vec<Option<usize>> {
    let mut distances = vec![None; cells.len()];
    distances[start] = Some(0);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some((position, distance)) = queue.pop_front()
    {
        let neighbours = [
            position.wrapping_sub(row_stride),
            position.wrapping_sub(1),
            position + 1,
            position + row_stride,
        ];
        for next in neighbours {
            if is_open(cells, next)
                && distances[next].is_none()
            {
                distances[next] = Some(distance + 1);
                queue.push_back((next, distance + 1));
            }
        }
    }

    distances
}

pub(crate) fn is_open(
    cells: &[u8],
    position: usize,
) -> bool {
    matches!(
        cells.get(position),
        Some(b'.' | b'@' | b'S')
    )
}

fn cheapest_assignment(
    distances: &[Vec<Option<usize>>],
) -> Option<usize> {
    distances
        .iter()
        .fold(
            HashMap::from([(0_u32, 0)]),
            |totals, robot_distances| {
                totals
                    .iter()
                    .cartesian_product(
                        robot_distances.iter().enumerate(),
                    )
                    .filter_map(
                        |(
                            (&occupied, &total),
                            (shelter, &distance),
                        )| {
                            let bit = 1 << shelter;
                            (occupied & bit == 0).then_some(
                                (
                                    occupied | bit,
                                    total + distance?,
                                ),
                            )
                        },
                    )
                    .into_grouping_map()
                    .min()
            },
        )
        .into_values()
        .min()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rstest::rstest;

    pub(crate) const FIRST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    pub(crate) const SECOND: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    pub(crate) const THIRD: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = [FIRST, SECOND, THIRD].join("\n\n");
        assert_eq!("48384", process(&input)?);
        Ok(())
    }

    #[rstest]
    #[case(FIRST, 28)]
    #[case(SECOND, 36)]
    #[case(THIRD, 48)]
    fn test_fewest_instructions(
        #[case] region: &str,
        #[case] expected: usize,
    ) {
        assert_eq!(
            Some(expected),
            fewest_instructions(region)
        );
    }

    #[test]
    fn test_unreachable_shelter_is_an_error() {
        assert!(process("#####\n#@#S#\n#####").is_err());
    }
}
