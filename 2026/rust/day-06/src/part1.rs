use itertools::Itertools;
use miette::{IntoDiagnostic, miette};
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
    let connections: Vec<(Light, Light)> = input
        .lines()
        .map(parse_line)
        .flatten_ok()
        .try_collect()?;

    Ok(connections
        .into_iter()
        .flat_map(|(a, b)| [(a, b), (b, a)])
        .into_grouping_map()
        .collect())
}

fn parse_line(
    line: &str,
) -> miette::Result<Vec<(Light, Light)>> {
    let (light, others) = line
        .split_once('-')
        .ok_or_else(|| miette!("no dash in {line:?}"))?;
    let light = light.parse().into_diagnostic()?;

    others
        .split(',')
        .map(|other| {
            Ok((light, other.parse().into_diagnostic()?))
        })
        .collect()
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
