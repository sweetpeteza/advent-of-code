use miette::miette;
use nom::{
    Finish, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, line_ending, multispace0},
    combinator::{all_consuming, opt},
    error::Error,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

pub(crate) const ITEM: i64 = 2026;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let program = parse(input)?;

    Ok(locate(&program, ITEM).to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Condition {
    Always,
    LessThan(i64),
    GreaterThan(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub(crate) operation: Operation,
    pub(crate) condition: Condition,
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Vec<Instruction>> {
    all_consuming(terminated(
        separated_list1(line_ending, instruction),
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

fn instruction(input: &str) -> IResult<&str, Instruction> {
    (operation, opt(condition))
        .map(|(operation, condition)| Instruction {
            operation,
            condition: condition
                .unwrap_or(Condition::Always),
        })
        .parse(input)
}

fn operation(input: &str) -> IResult<&str, Operation> {
    preceded(
        tag("acc = "),
        alt((
            preceded(tag("acc + "), complete::i64)
                .map(Operation::Add),
            terminated(complete::i64, tag(" - acc"))
                .map(Operation::SubtractFrom),
        )),
    )
    .parse(input)
}

fn condition(input: &str) -> IResult<&str, Condition> {
    preceded(
        tag(" if acc "),
        alt((
            preceded(tag("< "), complete::i64)
                .map(Condition::LessThan),
            preceded(tag("> "), complete::i64)
                .map(Condition::GreaterThan),
        )),
    )
    .parse(input)
}

pub(crate) fn locate(
    program: &[Instruction],
    item: i64,
) -> i64 {
    program.iter().fold(item, |acc, instruction| {
        if holds(instruction.condition, acc) {
            apply(instruction.operation, acc)
        } else {
            acc
        }
    })
}

fn holds(condition: Condition, acc: i64) -> bool {
    match condition {
        Condition::Always => true,
        Condition::LessThan(y) => acc < y,
        Condition::GreaterThan(y) => acc > y,
    }
}

pub(crate) fn apply(operation: Operation, acc: i64) -> i64 {
    match operation {
        Operation::Add(x) => acc + x,
        Operation::SubtractFrom(x) => x - acc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!("3545", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case(11, "acc = acc + -3", 8)]
    #[case(8, "acc = 93 - acc", 85)]
    #[case(90, "acc = acc + 10 if acc < 100", 100)]
    #[case(100, "acc = acc + 10 if acc < 100", 100)]
    #[case::not_greater_when_equal(
        100,
        "acc = acc + 10 if acc > 100",
        100
    )]
    fn test_locate(
        #[case] item: i64,
        #[case] program: &str,
        #[case] expected: i64,
    ) -> miette::Result<()> {
        assert_eq!(
            expected,
            locate(&parse(program)?, item)
        );
        Ok(())
    }

    #[rstest]
    #[case("acc = acc * 2")]
    #[case("acc = acc + 2 if acc = 3")]
    #[case("acc = acc + two")]
    fn test_rejects_unknown_instructions(
        #[case] line: &str,
    ) {
        assert!(parse(line).is_err());
    }
}
