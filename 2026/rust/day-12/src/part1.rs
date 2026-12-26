use miette::miette;
use nom::{
    Finish, IResult, Parser,
    bytes::complete::{is_a, tag},
    character::complete::{
        alphanumeric1, line_ending, multispace0,
        multispace1, satisfy,
    },
    combinator::{all_consuming, verify},
    error::Error,
    multi::separated_list1,
    sequence::{delimited, preceded, terminated},
};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
};

const EXPANSIONS: usize = 8;

const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;
const SIDES: [usize; 4] = [TOP, RIGHT, BOTTOM, LEFT];

type Grid<'a> = Vec<&'a [u8]>;
type Crossings = [[Option<usize>; 4]; 4];
type CrossingsByName = BTreeMap<u8, Crossings>;

struct Room<'a> {
    name: u8,
    recursive: Grid<'a>,
    mundane: Grid<'a>,
}

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let rooms = parse(input)?;

    fewest_steps(&rooms, EXPANSIONS)
        .map(|steps| steps.to_string())
        .ok_or_else(|| {
            miette!("no way through the workshop")
        })
}

fn fewest_steps(
    rooms: &[Room],
    expansions: usize,
) -> Option<usize> {
    let cells = BTreeMap::from([
        (b'.', [[Some(0); 4]; 4]),
        (b'#', [[None; 4]; 4]),
    ]);
    let mundane =
        cross_all(rooms, &cells, |room| &room.mundane);

    (0..=expansions).fold(mundane, |crossings, _| {
        cross_all(rooms, &crossings, |room| {
            &room.recursive
        })
    })[&b'T'][LEFT][RIGHT]
}

fn cross_all<'a>(
    rooms: &'a [Room<'a>],
    inner: &CrossingsByName,
    layout: impl Fn(&'a Room<'a>) -> &'a Grid<'a>,
) -> CrossingsByName {
    rooms
        .iter()
        .map(|room| {
            let grid = layout(room);
            (
                room.name,
                SIDES.map(|entry| {
                    cross_from(grid, inner, entry)
                }),
            )
        })
        .collect()
}

fn cross_from(
    grid: &[&[u8]],
    inner: &CrossingsByName,
    entry: usize,
) -> [Option<usize>; 4] {
    let size = grid.len();
    let mut exits = [None; 4];
    let mut visited = vec![[false; 4]; size * size];
    let mut queue: BinaryHeap<_> = (0..size)
        .map(|offset| match entry {
            TOP => (0, offset),
            RIGHT => (offset, size - 1),
            BOTTOM => (size - 1, offset),
            _ => (offset, 0),
        })
        .map(|position| Reverse((0, position, entry)))
        .collect();

    while let Some(Reverse((steps, (row, column), side))) =
        queue.pop()
    {
        if std::mem::replace(
            &mut visited[row * size + column][side],
            true,
        ) {
            continue;
        }
        let crossings = &inner[&grid[row][column]][side];
        for exit in SIDES {
            let Some(crossing) = crossings[exit] else {
                continue;
            };
            let steps = steps + crossing;
            match neighbour((row, column), exit, size) {
                Some(next) => queue.push(Reverse((
                    steps + 1,
                    next,
                    (exit + 2) % 4,
                ))),
                None => {
                    exits[exit] = exits[exit].map_or(
                        Some(steps),
                        |best: usize| Some(best.min(steps)),
                    )
                }
            }
        }
    }

    exits
}

fn neighbour(
    (row, column): (usize, usize),
    side: usize,
    size: usize,
) -> Option<(usize, usize)> {
    match side {
        TOP => Some((row.checked_sub(1)?, column)),
        RIGHT => Some((row, column + 1)),
        BOTTOM => Some((row + 1, column)),
        _ => Some((row, column.checked_sub(1)?)),
    }
    .filter(|&(row, column)| row < size && column < size)
}

fn parse(input: &str) -> miette::Result<Vec<Room<'_>>> {
    let rooms = all_consuming(terminated(
        separated_list1(multispace1, room),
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
    })?;
    let is_room = |name: &u8| {
        rooms.iter().any(|room| room.name == *name)
    };

    if !is_room(&b'T')
        || !rooms
            .iter()
            .flat_map(|room| room.recursive.iter())
            .all(|row| row.iter().all(is_room))
    {
        return Err(miette!("schematic is missing a room"));
    }
    Ok(rooms)
}

fn room(input: &str) -> IResult<&str, Room<'_>> {
    (
        delimited(
            tag("Room \""),
            satisfy(|name| name.is_ascii_alphanumeric()),
            tag("\":"),
        ),
        preceded(multispace1, square(alphanumeric1)),
        preceded(multispace1, square(is_a(".#"))),
    )
        .map(|(name, recursive, mundane)| Room {
            name: name as u8,
            recursive,
            mundane,
        })
        .parse(input)
}

fn square<'a>(
    row: impl Parser<
        &'a str,
        Output = &'a str,
        Error = Error<&'a str>,
    >,
) -> impl Parser<
    &'a str,
    Output = Grid<'a>,
    Error = Error<&'a str>,
> {
    verify(
        separated_list1(
            line_ending,
            row.map(str::as_bytes),
        ),
        |grid: &Grid| {
            grid.iter().all(|row| row.len() == grid.len())
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("19472200", process(EXAMPLE)?);
        Ok(())
    }

    #[rstest]
    #[case(0, 40)]
    #[case(8, 19472200)]
    fn test_fewest_steps(
        #[case] expansions: usize,
        #[case] expected: usize,
    ) -> miette::Result<()> {
        let rooms = parse(EXAMPLE)?;
        assert_eq!(
            Some(expected),
            fewest_steps(&rooms, expansions)
        );
        Ok(())
    }
}
