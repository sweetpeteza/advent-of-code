use miette::miette;
use std::iter::{once, repeat_n};

pub(crate) const UP: u8 = 1;
pub(crate) const RIGHT: u8 = 2;
pub(crate) const DOWN: u8 = 4;
pub(crate) const LEFT: u8 = 8;
const ALL: u8 = UP | RIGHT | DOWN | LEFT;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Tile {
    pub(crate) must: u8,
    pub(crate) may: u8,
}

const OBSTRUCTION: Tile = Tile { must: 0, may: 0 };

#[derive(Clone)]
pub(crate) struct Board {
    pub(crate) tiles: Vec<Tile>,
    pub(crate) stride: usize,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let time = print_time(&repair(parse(input)?))?;

    Ok(time.to_string())
}

pub(crate) fn parse(input: &str) -> miette::Result<Board> {
    let width = input.lines().next().map_or(0, str::len);
    let stride = width + 2;

    if input.lines().any(|line| line.len() != width) {
        return Err(miette!("rows have different widths"));
    }

    let border = || repeat_n(b'#', stride);
    let rows = input.lines().flat_map(|line| {
        once(b'#').chain(line.bytes()).chain(once(b'#'))
    });
    let tiles = border()
        .chain(rows)
        .chain(border())
        .map(parse_tile)
        .collect::<miette::Result<_>>()?;

    Ok(Board { tiles, stride })
}

fn parse_tile(symbol: u8) -> miette::Result<Tile> {
    let connections = match symbol {
        b'#' => return Ok(OBSTRUCTION),
        b'.' => return Ok(Tile { must: 0, may: ALL }),
        b'|' => UP | DOWN,
        b'-' => LEFT | RIGHT,
        b'F' => DOWN | RIGHT,
        b'7' => DOWN | LEFT,
        b'L' => UP | RIGHT,
        b'J' => UP | LEFT,
        _ => {
            return Err(miette!(
                "unknown tile {:?}",
                char::from(symbol)
            ));
        }
    };

    Ok(Tile {
        must: connections,
        may: connections,
    })
}

pub(crate) fn repair(
    Board { mut tiles, stride }: Board,
) -> Board {
    let mut pending: Vec<usize> = (0..tiles.len())
        .filter(|&at| tiles[at].may != 0)
        .collect();

    while let Some(at) = pending.pop() {
        let around = neighbours(at, stride);
        let deduced = deduce(
            tiles[at],
            around.map(|(side, facing, next)| {
                (side, facing, tiles[next])
            }),
        );

        if deduced != tiles[at] {
            tiles[at] = deduced;
            pending.extend(
                around
                    .map(|(_, _, next)| next)
                    .into_iter()
                    .filter(|&next| tiles[next].may != 0),
            );
        }
    }

    Board { tiles, stride }
}

pub(crate) fn neighbours(
    at: usize,
    stride: usize,
) -> [(u8, u8, usize); 4] {
    [
        (UP, DOWN, at - stride),
        (RIGHT, LEFT, at + 1),
        (DOWN, UP, at + stride),
        (LEFT, RIGHT, at - 1),
    ]
}

fn deduce(tile: Tile, around: [(u8, u8, Tile); 4]) -> Tile {
    let sides_where = |connects: fn(Tile) -> u8| {
        around
            .iter()
            .filter(|(_, facing, next)| {
                connects(*next) & facing != 0
            })
            .fold(0, |sides, (side, _, _)| sides | side)
    };
    let must = tile.must | sides_where(|next| next.must);
    let may = tile.may & sides_where(|next| next.may);

    if must.count_ones() == 2 {
        Tile { must, may: must }
    } else if may.count_ones() == 2 {
        Tile { must: may, may }
    } else {
        Tile { must, may }
    }
}

pub(crate) fn print_time(
    board: &Board,
) -> miette::Result<usize> {
    board
        .tiles
        .iter()
        .enumerate()
        .filter(|(_, tile)| {
            tile.may != 0 && tile.must == tile.may
        })
        .map(|(at, tile)| {
            let (row, column) =
                (at / board.stride, at % board.stride);
            let factor = row + 1000 * (column - 1);

            Ok(factor * base_print_time(tile.must)?)
        })
        .sum()
}

fn base_print_time(
    connections: u8,
) -> miette::Result<usize> {
    const VERTICAL: u8 = UP | DOWN;
    const HORIZONTAL: u8 = LEFT | RIGHT;
    const DOWN_RIGHT: u8 = DOWN | RIGHT;
    const DOWN_LEFT: u8 = DOWN | LEFT;
    const UP_RIGHT: u8 = UP | RIGHT;
    const UP_LEFT: u8 = UP | LEFT;

    match connections {
        VERTICAL => Ok(2),
        HORIZONTAL => Ok(3),
        DOWN_RIGHT => Ok(5),
        DOWN_LEFT => Ok(7),
        UP_RIGHT => Ok(11),
        UP_LEFT => Ok(13),
        _ => Err(miette!("traces contradict each other")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(
        "...#..\n......\nF...F.\nL..7..\n......\n...#..",
        "290521"
    )]
    #[case("F-7\n|#|\nL-J", "50104")]
    #[case(
        "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        "1853455"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
