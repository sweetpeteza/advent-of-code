use crate::part1::{Description, Point, parse};
use itertools::{Itertools, chain};
use miette::miette;
use std::collections::BTreeMap;

struct Equation<'a> {
    terms: BTreeMap<&'a str, i64>,
    total: Point,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let equations: Vec<_> = input
        .lines()
        .map(parse)
        .map_ok(|(name, description)| {
            equation(name, &description)
        })
        .try_collect()?;

    let (x, y) = solve("X", equations)
        .ok_or_else(|| miette!("X can't be located"))?;

    Ok(format!("{x},{y}"))
}

fn equation<'a>(
    name: &'a str,
    description: &Description<'a>,
) -> Equation<'a> {
    match *description {
        Description::At(point) => {
            simplified([(name, 1)], point)
        }
        Description::From(offset, base) => {
            simplified([(name, 1), (base, -1)], offset)
        }
        Description::Between(a, b) => simplified(
            [(name, 2), (a, -1), (b, -1)],
            (0, 0),
        ),
    }
}

fn simplified<'a>(
    terms: impl IntoIterator<Item = (&'a str, i64)>,
    (x, y): Point,
) -> Equation<'a> {
    let mut terms: BTreeMap<_, _> = terms
        .into_iter()
        .into_grouping_map()
        .sum()
        .into_iter()
        .collect();
    terms.retain(|_, count| *count != 0);

    let divisor = chain!(terms.values().copied(), [x, y])
        .fold(0, gcd)
        .max(1);
    terms.values_mut().for_each(|count| *count /= divisor);

    Equation {
        terms,
        total: (x / divisor, y / divisor),
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn solve(
    target: &str,
    mut equations: Vec<Equation>,
) -> Option<Point> {
    while let Some(solved) = equations.pop() {
        let unknown = solved
            .terms
            .keys()
            .find(|&&name| name != target);

        if let Some(unknown) = unknown {
            for equation in &mut equations {
                if equation.terms.contains_key(unknown) {
                    *equation = eliminate(
                        unknown, equation, &solved,
                    );
                }
            }
        } else if let Some(&count) =
            solved.terms.get(target)
        {
            let (x, y) = solved.total;
            return (x % count == 0 && y % count == 0)
                .then_some((x / count, y / count));
        }
    }

    None
}

fn eliminate<'a>(
    unknown: &str,
    equation: &Equation<'a>,
    solved: &Equation<'a>,
) -> Equation<'a> {
    let keep = solved.terms[unknown];
    let remove = equation.terms[unknown];
    let combine = |a, b| keep * a - remove * b;

    simplified(
        chain!(
            equation.terms.iter().map(|(&name, &count)| (
                name,
                combine(count, 0)
            )),
            solved.terms.iter().map(|(&name, &count)| (
                name,
                combine(0, count)
            )),
        ),
        (
            combine(equation.total.0, solved.total.0),
            combine(equation.total.1, solved.total.1),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::forwards(
        "A is at 1,2\nX is +3,-4 from A",
        "4,-2"
    )]
    #[case::backwards_through_offset(
        "A is at 1,2\nA is +3,-4 from X",
        "-2,6"
    )]
    #[case::backwards_through_midpoint(
        "A is at 1,2\nM is at 5,5\nM is between A and X",
        "9,8"
    )]
    #[case::needs_two_instructions_at_once(
        "M is at 5,5\nM is between A and X\nA is +4,-2 from X",
        "3,6"
    )]
    #[case::example_with_shovel_as_the_unknown(
        "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nX is between F and C\nF is at 9960,13817\nD is between E and B",
        "10185,13797"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }

    #[test]
    fn test_unanchored_x_is_an_error() {
        assert!(process("A is +1,+1 from X").is_err());
    }
}
