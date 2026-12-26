use crate::part1::parse;
use itertools::Itertools;
use std::collections::HashSet;

type Tree = (i32, i32);

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let trees = trees(&parse(input)?);

    let squares = trees
        .iter()
        .cartesian_product(&trees)
        .filter(|&(&from, &to)| is_square(&trees, from, to))
        .count();

    Ok(squares.to_string())
}

fn trees(grid: &[&[u8]]) -> HashSet<Tree> {
    (0..)
        .zip(grid)
        .flat_map(|(y, line)| {
            (0..).zip(*line).filter_map(
                move |(x, &cell)| {
                    (cell == b'#').then_some((x, y))
                },
            )
        })
        .collect()
}

fn is_square(
    trees: &HashSet<Tree>,
    (x1, y1): Tree,
    (x2, y2): Tree,
) -> bool {
    let (dx, dy) = (x2 - x1, y2 - y1);

    dx > 0
        && dy >= 0
        && trees.contains(&(x1 - dy, y1 + dx))
        && trees.contains(&(x2 - dy, y2 + dx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", "1")]
    #[case(".#...\n....#\n.....\n#....\n...#.", "1")]
    #[case("..#..\n.....\n#...#\n.....\n..#..", "1")]
    #[case(
        "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
        "1"
    )]
    #[case(
        "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
        "6"
    )]
    #[case(
        "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
        "6"
    )]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", "5")]
    #[case(
        "#######\n#######\n#######\n#######\n#######\n#######\n#######",
        "196"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
