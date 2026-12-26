use itertools::Itertools;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let grid: Vec<&[u8]> =
        input.lines().map(str::as_bytes).collect();

    let squares: usize = (0..grid.len())
        .map(|top| squares_from(&grid, top))
        .sum();

    Ok(squares.to_string())
}

fn squares_from(grid: &[&[u8]], top: usize) -> usize {
    grid[top]
        .iter()
        .positions(|&cell| cell == b'#')
        .tuple_combinations()
        .filter(|&(left, right)| {
            let bottom = top + right - left;
            is_tree(grid, bottom, left)
                && is_tree(grid, bottom, right)
        })
        .count()
}

fn is_tree(grid: &[&[u8]], row: usize, col: usize) -> bool {
    grid.get(row).and_then(|cells| cells.get(col))
        == Some(&b'#')
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", "1")]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", "1")]
    #[case(".....\n.....\n.##..\n.##..\n.....", "1")]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", "1")]
    #[case("#..#\n.##.\n.##.\n#..#", "2")]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", "2")]
    #[case(
        "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
        "2"
    )]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", "2")]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", "5")]
    #[case("#####\n#####\n#####\n#####\n#####", "30")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
