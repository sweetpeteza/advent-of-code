use crate::part1::{
    Board, DOWN, LEFT, RIGHT, Tile, UP, neighbours, parse,
    print_time, repair,
};
use miette::miette;

#[derive(Clone)]
struct Circuit {
    board: Board,
    far_ends: Vec<usize>,
    missing_joins: usize,
}

#[derive(Clone, Copy)]
struct Decision {
    at: usize,
    side: u8,
    join: bool,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let time = print_time(&close_loop(parse(input)?)?)?;

    Ok(time.to_string())
}

fn close_loop(board: Board) -> miette::Result<Board> {
    let repaired = repair(board);
    let known_joins = repaired
        .tiles
        .iter()
        .enumerate()
        .flat_map(|(at, tile)| decide(at, tile.must, true))
        .collect();

    settle(unjoined(repaired), known_joins)
        .and_then(search)
        .map(|circuit| circuit.board)
        .ok_or_else(|| {
            miette!("traces cannot form a single loop")
        })
}

fn unjoined(Board { tiles, stride }: Board) -> Circuit {
    Circuit {
        far_ends: (0..tiles.len()).collect(),
        missing_joins: tiles
            .iter()
            .filter(|tile| tile.may != 0)
            .count(),
        board: Board {
            tiles: tiles
                .into_iter()
                .map(|tile| Tile { must: 0, ..tile })
                .collect(),
            stride,
        },
    }
}

fn decide(
    at: usize,
    sides: u8,
    join: bool,
) -> impl Iterator<Item = Decision> {
    [UP, RIGHT, DOWN, LEFT]
        .into_iter()
        .filter(move |side| sides & side != 0)
        .map(move |side| Decision { at, side, join })
}

fn search(circuit: Circuit) -> Option<Circuit> {
    if circuit.missing_joins == 0 {
        return Some(circuit);
    }

    let guess =
        circuit.board.tiles.iter().enumerate().find_map(
            |(at, tile)| {
                decide(at, tile.may & !tile.must, true)
                    .next()
            },
        )?;
    let opposite = Decision {
        join: false,
        ..guess
    };

    settle(circuit.clone(), vec![guess])
        .and_then(search)
        .or_else(|| {
            settle(circuit, vec![opposite]).and_then(search)
        })
}

fn settle(
    mut circuit: Circuit,
    mut decisions: Vec<Decision>,
) -> Option<Circuit> {
    while let Some(Decision { at, side, join }) =
        decisions.pop()
    {
        let tile = circuit.board.tiles[at];
        let joined = tile.must & side != 0;
        let open = tile.may & side != 0;

        if joined || !open {
            if joined == join {
                continue;
            }
            return None;
        }

        let (facing, next) =
            across(&circuit.board, at, side)?;

        if join {
            if circuit.far_ends[at] == next
                && circuit.missing_joins > 1
            {
                return None;
            }
            circuit.board.tiles[at].must |= side;
            circuit.board.tiles[next].must |= facing;
            decisions.extend(link(&mut circuit, at, next));
        } else {
            circuit.board.tiles[at].may &= !side;
            circuit.board.tiles[next].may &= !facing;
        }

        for changed in [at, next] {
            let Tile { must, may } =
                circuit.board.tiles[changed];
            let undecided = may & !must;

            match (must.count_ones(), may.count_ones()) {
                (3.., _) | (_, ..2) => return None,
                (2, _) => decisions.extend(decide(
                    changed, undecided, false,
                )),
                (_, 2) => decisions.extend(decide(
                    changed, undecided, true,
                )),
                _ => {}
            }
        }
    }

    Some(circuit)
}

fn across(
    board: &Board,
    at: usize,
    side: u8,
) -> Option<(u8, usize)> {
    neighbours(at, board.stride)
        .into_iter()
        .find(|&(towards, _, _)| towards == side)
        .map(|(_, facing, next)| (facing, next))
}

fn link(
    circuit: &mut Circuit,
    from: usize,
    to: usize,
) -> Option<Decision> {
    let start = circuit.far_ends[from];
    let end = circuit.far_ends[to];
    circuit.far_ends[start] = end;
    circuit.far_ends[end] = start;
    circuit.missing_joins -= 1;

    let undecided = circuit.board.tiles[start].may
        & !circuit.board.tiles[start].must;

    neighbours(start, circuit.board.stride)
        .into_iter()
        .find(|&(side, _, next)| {
            next == end
                && undecided & side != 0
                && circuit.missing_joins > 1
        })
        .map(|(side, _, _)| Decision {
            at: start,
            side,
            join: false,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;
    use rstest::rstest;

    const SMALL: &str =
        "...#..\n......\nF...F.\nL..7..\n......\n...#..";
    const LARGE: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........";

    #[rstest]
    #[case(SMALL, "662985")]
    #[case("F-7\n|#|\nL-J", "50104")]
    #[case(LARGE, "2663193")]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }

    #[rstest]
    #[case(
        SMALL,
        "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ"
    )]
    #[case(
        LARGE,
        "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J"
    )]
    #[case::needs_a_guess(
        "......\n...|..\n..|...\nL.....",
        "F--7F7\n|F7|||\n|||LJ|\nLJL--J"
    )]
    fn test_close_loop(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(
            expected,
            draw(&close_loop(parse(input)?)?)
        );
        Ok(())
    }

    #[rstest]
    #[case::two_separate_loops("F7F7\nLJLJ")]
    #[case::dead_end("...")]
    fn test_unsolvable(#[case] input: &str) {
        assert!(process(input).is_err());
    }

    fn draw(board: &Board) -> String {
        board
            .tiles
            .chunks(board.stride)
            .dropping(1)
            .dropping_back(1)
            .map(|row| {
                row[1..row.len() - 1]
                    .iter()
                    .map(symbol)
                    .collect::<String>()
            })
            .join("\n")
    }

    fn symbol(tile: &Tile) -> char {
        const SHAPES: [(char, u8); 7] = [
            ('#', 0),
            ('|', UP | DOWN),
            ('-', LEFT | RIGHT),
            ('F', DOWN | RIGHT),
            ('7', DOWN | LEFT),
            ('L', UP | RIGHT),
            ('J', UP | LEFT),
        ];

        SHAPES
            .into_iter()
            .find(|&(_, sides)| sides == tile.must)
            .map_or('?', |(shape, _)| shape)
    }
}
