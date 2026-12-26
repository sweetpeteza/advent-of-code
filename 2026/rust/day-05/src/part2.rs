use crate::part1::{Button, parse, press};
use std::collections::HashSet;

const LARGEST_DISPLAY: u64 = 9999;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let buttons = parse(input)?;
    let sum: u64 = reachable(&buttons)?.iter().sum();

    Ok(sum.to_string())
}

fn reachable(
    buttons: &[Button],
) -> miette::Result<HashSet<u64>> {
    let mut displayed = HashSet::from([0]);
    let mut unexplored = vec![0];

    while let Some(value) = unexplored.pop() {
        for &button in buttons {
            let next = press_within_display(button, value)?;
            if displayed.insert(next) {
                unexplored.push(next);
            }
        }
    }

    Ok(displayed)
}

fn press_within_display(
    button: Button,
    value: u64,
) -> miette::Result<u64> {
    let next = press(button, value)?;
    Ok(if next > LARGEST_DISPLAY { value } else { next })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::parse_button;
    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("35332647", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case("[*2]", 4096, 8192)]
    #[case("[*2]", 8192, 8192)]
    #[case("[3]", 1234, 1234)]
    #[case("[oct]", 4095, 7777)]
    #[case("[oct]", 4096, 4096)]
    #[case::leading_zeros_not_counted(
        "[1->000]", 1234, 234
    )]
    fn test_press_within_display(
        #[case] button: &str,
        #[case] value: u64,
        #[case] expected: u64,
    ) -> miette::Result<()> {
        assert_eq!(
            expected,
            press_within_display(
                parse_button(button)?,
                value
            )?
        );
        Ok(())
    }
}
