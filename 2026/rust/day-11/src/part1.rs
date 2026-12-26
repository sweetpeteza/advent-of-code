use miette::{IntoDiagnostic, miette};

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
    input.lines().map(parse_instruction).collect()
}

fn parse_instruction(
    line: &str,
) -> miette::Result<Instruction> {
    let (operation, condition) =
        line.split_once(" if ").map_or(
            (line, None),
            |(operation, condition)| {
                (operation, Some(condition))
            },
        );

    Ok(Instruction {
        operation: parse_operation(operation)?,
        condition: condition.map_or(
            Ok(Condition::Always),
            parse_condition,
        )?,
    })
}

fn parse_operation(
    text: &str,
) -> miette::Result<Operation> {
    if let Some(x) = text.strip_prefix("acc = acc + ") {
        return Ok(Operation::Add(parse_number(x)?));
    }

    text.strip_prefix("acc = ")
        .and_then(|rest| rest.strip_suffix(" - acc"))
        .ok_or_else(|| miette!("unknown operation: {text}"))
        .and_then(parse_number)
        .map(Operation::SubtractFrom)
}

fn parse_condition(
    text: &str,
) -> miette::Result<Condition> {
    if let Some(y) = text.strip_prefix("acc < ") {
        return Ok(Condition::LessThan(parse_number(y)?));
    }

    text.strip_prefix("acc > ")
        .ok_or_else(|| miette!("unknown condition: {text}"))
        .and_then(parse_number)
        .map(Condition::GreaterThan)
}

fn parse_number(text: &str) -> miette::Result<i64> {
    text.parse().into_diagnostic()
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
