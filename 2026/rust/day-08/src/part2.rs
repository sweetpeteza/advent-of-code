use crate::part1::parse;
use itertools::Itertools;
use miette::ensure;
use std::iter::successors;

const EXTRA_START: usize = 100_000_000_000_000;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let challenge = parse(input)?;
    let seed = challenge.seed.chars().collect_vec();
    ensure!(
        seed.len() >= 2,
        "seed is too short to extend"
    );

    let first = EXTRA_START + challenge.start - 1;

    Ok((first..first + challenge.length)
        .filter_map(|index| letter_at(&seed, index))
        .collect())
}

fn letter_at(seed: &[char], index: usize) -> Option<char> {
    successors(Some(index), |&index| {
        index.checked_sub(seed.len()).map(copied_from)
    })
    .last()
    .map(|index| seed[index])
}

fn copied_from(appended: usize) -> usize {
    let step = (8 * appended + 1).isqrt().div_ceil(2);
    let appended_before = step * (step - 1) / 2;
    let last_copied = 2 * (step - 1);

    last_copied - (appended - appended_before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::extend_to;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
        assert_eq!("edebcaac", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case("ab")]
    #[case("abc")]
    #[case("abcde")]
    #[case("abcdefgh")]
    #[case("abcdefghijklmnopqrstuvwxyz")]
    fn test_letter_at_matches_extending(
        #[case] seed: &str,
    ) {
        let extended = extend_to(seed, 20_000).unwrap();
        let seed = seed.chars().collect_vec();

        let traced = (0..extended.len())
            .filter_map(|index| letter_at(&seed, index))
            .collect_vec();

        assert_eq!(extended, traced);
    }
}
