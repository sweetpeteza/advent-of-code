use itertools::Itertools;
use miette::miette;
use nom::{
    Finish, Parser,
    character::complete::{self, line_ending, multispace0},
    combinator::all_consuming,
    error::Error,
    multi::separated_list1,
    sequence::terminated,
};
use std::collections::HashMap;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let counts = parse(input)?.into_iter().fold(
        HashMap::<u64, usize>::new(),
        |mut counts, entry| {
            *counts.entry(entry).or_default() += 1;
            counts
        },
    );

    let product: u64 = counts
        .into_iter()
        .k_largest_by_key(3, |&(entry, count)| {
            (count, entry)
        })
        .map(|(entry, _)| entry)
        .product();

    Ok(product.to_string())
}

pub(crate) fn parse(
    input: &str,
) -> miette::Result<Vec<u64>> {
    all_consuming(terminated(
        separated_list1(line_ending, complete::u64),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "5\n2\n100\n7\n5\n2\n7\n5";
        assert_eq!("70", process(input)?);
        Ok(())
    }
}
