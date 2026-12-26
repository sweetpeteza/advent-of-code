use itertools::Itertools;
use miette::{IntoDiagnostic, miette};
use std::collections::HashMap;

pub(crate) type Point = (i64, i64);

pub(crate) enum Description<'a> {
    At(Point),
    From(Point, &'a str),
    Between(&'a str, &'a str),
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let instructions: Vec<_> =
        input.lines().map(parse).try_collect()?;

    let (x, y) =
        find("SHOVEL", &instructions).ok_or_else(|| {
            miette!("SHOVEL can't be located")
        })?;

    Ok(format!("{x},{y}"))
}

pub(crate) fn parse(
    line: &str,
) -> miette::Result<(&str, Description<'_>)> {
    let words = line.split_whitespace().collect_vec();

    match words[..] {
        [name, "is", "at", point] => Ok((
            name,
            Description::At(parse_point(point)?),
        )),
        [name, "is", offset, "from", base] => Ok((
            name,
            Description::From(parse_point(offset)?, base),
        )),
        [name, "is", "between", a, "and", b] => {
            Ok((name, Description::Between(a, b)))
        }
        _ => Err(miette!("unknown instruction `{line}`")),
    }
}

fn parse_point(text: &str) -> miette::Result<Point> {
    let (x, y) = text
        .split_once(',')
        .ok_or_else(|| miette!("bad point `{text}`"))?;

    Ok((
        x.parse().into_diagnostic()?,
        y.parse().into_diagnostic()?,
    ))
}

fn find(
    target: &str,
    instructions: &[(&str, Description)],
) -> Option<Point> {
    let mut known = HashMap::new();

    while !known.contains_key(target) {
        let known_before = known.len();
        for (name, description) in instructions {
            if let Some(point) = locate(description, &known)
            {
                known.insert(*name, point);
            }
        }
        if known.len() == known_before {
            return None;
        }
    }

    known.get(target).copied()
}

fn locate(
    description: &Description,
    known: &HashMap<&str, Point>,
) -> Option<Point> {
    match description {
        Description::At(point) => Some(*point),
        Description::From((dx, dy), base) => {
            let (x, y) = known.get(base)?;
            Some((x + dx, y + dy))
        }
        Description::Between(a, b) => {
            let (ax, ay) = known.get(a)?;
            let (bx, by) = known.get(b)?;
            Some((halfway(*ax, *bx)?, halfway(*ay, *by)?))
        }
    }
}

fn halfway(a: i64, b: i64) -> Option<i64> {
    let sum = a + b;
    (sum % 2 == 0).then_some(sum / 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example(
        "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B",
        "10185,13797"
    )]
    #[case::only_first_description_resolves(
        "A is at 1,2\nSHOVEL is +1,+1 from A\nSHOVEL is between A and B",
        "2,3"
    )]
    #[case::only_last_description_resolves(
        "A is at 1,2\nSHOVEL is between A and B\nSHOVEL is +1,+1 from A",
        "2,3"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }

    #[test]
    fn test_unreachable_shovel_is_an_error() {
        assert!(process("SHOVEL is +1,+1 from A").is_err());
    }
}
