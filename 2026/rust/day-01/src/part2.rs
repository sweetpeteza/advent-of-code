use itertools::Itertools;
use miette::IntoDiagnostic;
use std::collections::HashMap;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let counts = input
        .lines()
        .map(|line| line.parse::<u64>().into_diagnostic())
        .fold_ok(
            HashMap::<u64, usize>::new(),
            |mut counts, entry| {
                *counts.entry(entry).or_default() += 1;
                counts
            },
        )?;

    let product: u64 = counts
        .into_iter()
        .k_smallest_by_key(3, |&(entry, count)| {
            (count, entry)
        })
        .map(|(entry, _)| entry)
        .product();

    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input =
            "5\n2\n3\n7\n5\n2\n7\n5\n100\n100\n100\n100";
        assert_eq!("42", process(input)?);
        Ok(())
    }
}
