use itertools::Itertools;
use miette::miette;
use nom::{
    Finish, IResult, Parser,
    bytes::complete::tag,
    character::complete::{
        self, alpha1, line_ending, multispace0,
    },
    combinator::all_consuming,
    error::Error,
    sequence::{delimited, preceded, terminated},
};

pub(crate) struct Challenge<'a> {
    pub(crate) seed: &'a str,
    pub(crate) start: usize,
    pub(crate) length: usize,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let challenge = parse(input)?;

    password(&challenge)
        .ok_or_else(|| miette!("password is out of reach"))
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Challenge<'_>> {
    all_consuming(terminated(challenge, multispace0))
        .parse(input)
        .finish()
        .map(|(_, parsed)| parsed)
        .map_err(|error: Error<&str>| {
            miette!(
                "can't parse {:?}",
                error
                    .input
                    .lines()
                    .next()
                    .unwrap_or_default()
            )
        })
}

fn challenge(input: &str) -> IResult<&str, Challenge<'_>> {
    (
        delimited(tag("Seed: "), alpha1, line_ending),
        delimited(
            tag("Password start: "),
            complete::usize,
            line_ending,
        ),
        preceded(
            tag("Password length: "),
            complete::usize,
        ),
    )
        .map(|(seed, start, length)| Challenge {
            seed,
            start,
            length,
        })
        .parse(input)
}

fn password(challenge: &Challenge) -> Option<String> {
    let first = challenge.start.checked_sub(1)?;
    let end = first + challenge.length;
    let letters = extend_to(challenge.seed, end)?;

    letters.get(first..end).map(String::from_iter)
}

pub(crate) fn extend_to(
    seed: &str,
    length: usize,
) -> Option<Vec<char>> {
    let mut letters = seed.chars().collect_vec();

    for step in 1.. {
        if letters.len() >= length {
            break;
        }
        let copied =
            letters.get(step - 1..2 * step - 1)?.to_vec();
        letters.extend(copied.iter().rev());
    }

    Some(letters)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
        assert_eq!("dceacbed", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case(6, "abcdea")]
    #[case(8, "abcdeacb")]
    #[case(11, "abcdeacbedc")]
    #[case(15, "abcdeacbedccaed")]
    #[case(20, "abcdeacbedccaedebcae")]
    #[case(26, "abcdeacbedccaedebcaecdebca")]
    #[case(33, "abcdeacbedccaedebcaecdebcaaccdebc")]
    #[case(41, "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb")]
    #[case(
        50,
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde"
    )]
    #[case(
        60,
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd"
    )]
    #[case(
        71,
        "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
    )]
    fn test_extend_to(
        #[case] length: usize,
        #[case] expected: &str,
    ) {
        assert_eq!(
            Some(expected.chars().collect_vec()),
            extend_to("abcde", length)
        );
    }
}
