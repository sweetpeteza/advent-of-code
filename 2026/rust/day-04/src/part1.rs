use itertools::Itertools;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let instructions: usize =
        input.lines().map(fewest_instructions).sum();

    Ok(instructions.to_string())
}

pub(crate) fn fewest_instructions(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&length| repeats_every(barcode, length))
        .unwrap_or(barcode.len())
}

fn repeats_every(barcode: &str, length: usize) -> bool {
    (0..length).all(|start| {
        barcode
            .bytes()
            .skip(start)
            .step_by(length)
            .filter(|&colour| colour != b'?')
            .all_equal()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!("16", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case::clash_hidden_by_gap("r?g", 3)]
    fn test_fewest_instructions(
        #[case] barcode: &str,
        #[case] expected: usize,
    ) {
        assert_eq!(expected, fewest_instructions(barcode));
    }
}
