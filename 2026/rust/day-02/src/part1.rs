use itertools::{Itertools, process_results};
use miette::miette;
use std::iter::once;

const WAYPOINTS: &str = "roygbv";

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let positions =
        once('r').chain(input.trim().chars()).map(position);

    let total: usize =
        process_results(positions, |positions| {
            positions
                .tuple_windows()
                .map(|(from, to)| distance(from, to))
                .sum()
        })?;

    Ok(total.to_string())
}

fn position(colour: char) -> miette::Result<usize> {
    WAYPOINTS
        .find(colour)
        .ok_or_else(|| miette!("unknown colour `{colour}`"))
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
