use crate::part1::fewest_instructions;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let barcode: String = input.lines().collect();

    Ok(fewest_instructions(&barcode).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!("16", process(input)?);
        Ok(())
    }
}
