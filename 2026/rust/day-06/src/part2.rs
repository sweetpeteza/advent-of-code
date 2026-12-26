use crate::part1::{
    Light, Wires, corners, distances_from, parse,
};
use itertools::{Itertools, iproduct};
use miette::miette;
use std::collections::HashMap;

type Point = (i32, i32);

const ANCHORS: [(Light, Point); 3] =
    [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const WANTED: Light = 2026;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let (x, y) = locate(input, ANCHORS, WANTED)?;

    Ok(format!("{x},{y}"))
}

fn locate(
    input: &str,
    anchors: [(Light, Point); 3],
    wanted: Light,
) -> miette::Result<Point> {
    let grid = unfold(&parse(input)?)?;
    let cell = |light: Light| {
        grid.get(&light)
            .copied()
            .ok_or_else(|| miette!("no light {light}"))
    };
    let anchors: Vec<(Point, Point)> = anchors
        .into_iter()
        .map(|(light, position)| {
            cell(light).map(|cell| (cell, position))
        })
        .try_collect()?;

    place(&anchors, cell(wanted)?)
}

fn unfold(
    wires: &Wires,
) -> miette::Result<HashMap<Light, Point>> {
    let corner = corners(wires)
        .next()
        .ok_or_else(|| miette!("no corners"))?;
    let from_corner = distances_from(wires, corner);
    let (side, next_corner) = corners(wires)
        .filter(|&other| other != corner)
        .filter_map(|other| {
            Some((*from_corner.get(&other)?, other))
        })
        .min()
        .ok_or_else(|| miette!("only one corner"))?;
    let from_next_corner =
        distances_from(wires, next_corner);

    Ok(from_corner
        .into_iter()
        .map(|(light, near)| {
            let far = from_next_corner[&light];
            let x = (near - far + side) / 2;
            let y = (near + far - side) / 2;
            (light, (x, y))
        })
        .collect())
}

fn place(
    anchors: &[(Point, Point)],
    wanted: Point,
) -> miette::Result<Point> {
    let &[
        (cell, position),
        (other_cell, other_position),
        ..,
    ] = anchors
    else {
        return Err(miette!("too few anchors"));
    };
    let spacing = manhattan(position, other_position)
        / manhattan(cell, other_cell);

    iproduct!(
        [false, true],
        [-spacing, spacing],
        [-spacing, spacing]
    )
    .map(|(transposed, x_step, y_step)| {
        move |(x, y): Point| {
            let (dx, dy) = (x - cell.0, y - cell.1);
            let (dx, dy) = if transposed {
                (dy, dx)
            } else {
                (dx, dy)
            };
            (
                position.0 + dx * x_step,
                position.1 + dy * y_step,
            )
        }
    })
    .filter(|placement| {
        anchors.iter().all(|&(cell, position)| {
            placement(cell) == position
        })
    })
    .exactly_one()
    .map(|placement| placement(wanted))
    .map_err(|_| miette!("no single placement fits"))
}

fn manhattan((x1, y1): Point, (x2, y2): Point) -> i32 {
    (x2 - x1).abs() + (y2 - y1).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    const EXAMPLE: &str =
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[rstest]
    #[case::puzzle_example([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], (12, 22))]
    #[case::mirrored([(1, (11, 20)), (2, (10, 18)), (3, (12, 20))], (12, 18))]
    #[case::three_apart([(1, (3, 0)), (2, (0, 6)), (3, (6, 0))], (6, 6))]
    fn test_locate(
        #[case] anchors: [(Light, Point); 3],
        #[case] expected: Point,
    ) -> miette::Result<()> {
        assert_eq!(expected, locate(EXAMPLE, anchors, 7)?);
        Ok(())
    }

    #[rstest]
    #[case::uneven_spacing([(1, (0, 0)), (2, (-1, 3)), (3, (1, 0))])]
    #[case::ambiguous_mirror([(4, (0, 0)), (1, (0, 1)), (3, (0, 2))])]
    fn test_locate_rejects(
        #[case] anchors: [(Light, Point); 3],
    ) {
        assert!(locate(EXAMPLE, anchors, 7).is_err());
    }
}
