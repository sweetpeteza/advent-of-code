use itertools::Itertools;
use miette::miette;
use nom::{
    Finish, Parser,
    character::complete::{multispace0, one_of},
    combinator::all_consuming,
    error::Error,
    multi::many1,
    sequence::terminated,
};
use std::iter::once;

const WAYPOINTS: &str = "roygbv";

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let total: usize = once('r')
        .chain(parse(input)?)
        .filter_map(|colour| WAYPOINTS.find(colour))
        .tuple_windows()
        .map(|(from, to)| distance(from, to))
        .sum();

    Ok(total.to_string())
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Vec<char>> {
    all_consuming(terminated(
        many1(one_of(WAYPOINTS)),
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

fn distance(from: usize, to: usize) -> usize {
    let lap = WAYPOINTS.len();
    (to + lap - from - 1) % lap + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
