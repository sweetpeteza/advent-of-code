use itertools::Itertools;
use miette::miette;
use nom::{
    Finish, IResult, Parser,
    character::complete::{
        self, char, line_ending, multispace0,
    },
    combinator::all_consuming,
    error::Error,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
};
use std::collections::{
    HashMap, HashSet, VecDeque, hash_map::Entry,
};

pub(crate) type Light = u32;
pub(crate) type Wires = HashMap<Light, HashSet<Light>>;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let wires = parse(input)?;

    Ok(middle_light(&wires)?.to_string())
}

pub(crate) fn parse(input: &str) -> miette::Result<Wires> {
    let connections = all_consuming(terminated(
        separated_list1(line_ending, connections),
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
    })?;

    Ok(connections
        .into_iter()
        .flat_map(|(light, others)| {
            others.into_iter().flat_map(move |other| {
                [(light, other), (other, light)]
            })
        })
        .into_grouping_map()
        .collect())
}

fn connections(
    input: &str,
) -> IResult<&str, (Light, Vec<Light>)> {
    separated_pair(
        complete::u32,
        char('-'),
        separated_list1(char(','), complete::u32),
    )
    .parse(input)
}

fn middle_light(wires: &Wires) -> miette::Result<Light> {
    let distances_from_corners = corners(wires)
        .map(|corner| distances_from(wires, corner))
        .collect_vec();

    wires
        .keys()
        .copied()
        .filter(|light| {
            distances_from_corners
                .iter()
                .map(|distances| distances.get(light))
                .all_equal()
        })
        .exactly_one()
        .map_err(|_| miette!("no single middle light"))
}

pub(crate) fn corners(
    wires: &Wires,
) -> impl Iterator<Item = Light> {
    wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&corner, _)| corner)
}

pub(crate) fn distances_from(
    wires: &Wires,
    start: Light,
) -> HashMap<Light, i32> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([(start, 0)]);

    while let Some((light, distance)) = queue.pop_front() {
        for &neighbour in &wires[&light] {
            if let Entry::Vacant(unvisited) =
                distances.entry(neighbour)
            {
                unvisited.insert(distance + 1);
                queue.push_back((neighbour, distance + 1));
            }
        }
    }

    distances
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
        "6"
    )]
    #[case::wire_listed_from_both_ends(
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3,7",
        "6"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }

    #[rstest]
    #[case::no_lights("")]
    #[case::no_dash("7")]
    #[case::even_sided_grid("1-2,3\n4-2,3")]
    fn test_process_rejects(#[case] input: &str) {
        assert!(process(input).is_err());
    }
}
