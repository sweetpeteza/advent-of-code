use miette::{IntoDiagnostic, miette};
use nom::{
    Finish, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{
        self, char, digit1, multispace0, space1,
    },
    combinator::{all_consuming, value},
    error::Error,
    multi::separated_list1,
    sequence::{
        delimited, preceded, separated_pair, terminated,
    },
};
use std::{collections::HashSet, iter::once};

const PRESSES: usize = 3;

#[derive(Clone, Copy)]
pub(crate) enum Button<'a> {
    Append(&'a str),
    Multiply(u64),
    Divide(u64),
    Replace(&'a str, &'a str),
    Octal,
    Backspace,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let buttons = parse(input)?;
    let sum: u64 =
        reachable(&buttons, PRESSES)?.iter().sum();

    Ok(sum.to_string())
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Vec<Button<'_>>> {
    all_consuming(terminated(
        separated_list1(space1, button),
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

fn button(input: &str) -> IResult<&str, Button<'_>> {
    delimited(
        char('['),
        alt((
            value(Button::Octal, tag("oct")),
            value(Button::Backspace, tag("bksp")),
            preceded(char('*'), complete::u64)
                .map(Button::Multiply),
            preceded(char('/'), complete::u64)
                .map(Button::Divide),
            separated_pair(digit1, tag("->"), digit1).map(
                |(from, to)| Button::Replace(from, to),
            ),
            digit1.map(Button::Append),
        )),
        char(']'),
    )
    .parse(input)
}

fn reachable(
    buttons: &[Button],
    presses: usize,
) -> miette::Result<HashSet<u64>> {
    (0..presses).try_fold(
        HashSet::from([0]),
        |displayed, _| {
            displayed
                .iter()
                .flat_map(|&value| {
                    once(Ok(value)).chain(
                        buttons.iter().map(
                            move |&button| {
                                press(button, value)
                            },
                        ),
                    )
                })
                .collect()
        },
    )
}

pub(crate) fn press(
    button: Button,
    value: u64,
) -> miette::Result<u64> {
    match button {
        Button::Append(digits) => {
            format!("{value}{digits}")
                .parse()
                .into_diagnostic()
        }
        Button::Multiply(factor) => Ok(value * factor),
        Button::Divide(divisor) => Ok(value / divisor),
        Button::Replace(from, to) => value
            .to_string()
            .replace(from, to)
            .parse()
            .into_diagnostic(),
        Button::Octal => {
            format!("{value:o}").parse().into_diagnostic()
        }
        Button::Backspace => Ok(value / 10),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("4268", process(input)?);
        Ok(())
    }

    #[test]
    fn test_reachable() -> miette::Result<()> {
        let buttons =
            parse("[9] [*9] [/2] [1->9] [oct] [bksp]")?;
        let expected = HashSet::from([
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81,
            89, 99, 119, 121, 143, 729, 819, 891, 999,
        ]);
        assert_eq!(expected, reachable(&buttons, PRESSES)?);
        Ok(())
    }

    #[rstest]
    #[case("[3]", 0, 3)]
    #[case("[3]", 3, 33)]
    #[case("[*11]", 0, 0)]
    #[case("[*11]", 123, 1353)]
    #[case("[/7]", 118, 16)]
    #[case("[/7]", 16, 2)]
    #[case("[1->8]", 101, 808)]
    #[case("[0->8]", 0, 8)]
    #[case("[oct]", 123, 173)]
    #[case("[oct]", 173, 255)]
    #[case("[bksp]", 26, 2)]
    #[case("[bksp]", 2, 0)]
    #[case("[bksp]", 0, 0)]
    #[case::leading_zero_dropped("[1->0]", 12, 2)]
    fn test_press(
        #[case] button: &str,
        #[case] value: u64,
        #[case] expected: u64,
    ) -> miette::Result<()> {
        assert_eq!(
            expected,
            press(parse(button)?[0], value)?
        );
        Ok(())
    }
}
