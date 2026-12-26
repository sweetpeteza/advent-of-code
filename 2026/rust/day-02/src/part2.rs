use crate::part1;
use itertools::Itertools;

const FURTHEST_FIRST: &str = "rvbgyo";

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let program: String = part1::parse(input)?
        .into_iter()
        .sorted_by_key(|&colour| {
            FURTHEST_FIRST.find(colour)
        })
        .collect();

    part1::process(&program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
