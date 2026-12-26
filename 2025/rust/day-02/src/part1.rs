use rstest::rstest;
use std::ops::RangeInclusive;

use itertools::*;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let ranges = input.split(',').collect::<Vec<&str>>();

    let range_with_dups = ranges
        .iter()
        .map(|s| (s.to_string(), get_range(*s)))
        .collect::<Vec<(String, RangeInclusive<i32>)>>()
        .iter()
        .map(|(_, range)| {
            range
                .clone()
                .into_iter()
                .filter(|r| !is_valid_digit(*r))
                .sum::<i32>()
        })
        .sum::<i32>();

    Ok(range_with_dups.to_string())
}

fn is_valid_digit(input: i32) -> bool {
    let input_str = input.to_string();

    let repeats = (input_str.len()..0).fold(Vec::new(), |acc,v| {
        let combos = &input_str.chars().collect::<Vec<char>>().windows(v).collect();
        let r = combos.iter().any(|c|);
        acc
    });

    true
}


fn get_range(input: &str) -> RangeInclusive<i32> {
    let range_separtor =
        input.find('-').expect("separator not found");
    let start = input[0..range_separtor]
        .parse::<i32>()
        .expect("first number not found");
    let end = input[(range_separtor + 1)..]
        .parse::<i32>()
        .expect("last number not found");

    start..=end
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_process() -> miette::Result<()> {
    //     let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    //     assert_eq!("1227775554", process(input)?);
    //     Ok(())
    // }

    #[rstest]
    #[case(22, false)]
    #[case(21, true)]
    #[case(1235123, false)]
    fn test_valid_digit(
        #[case] input: i32,
        #[case] expected: bool,
    ) -> miette::Result<()> {
        assert_eq!(is_valid_digit(input), expected);
        Ok(())
    }
}
