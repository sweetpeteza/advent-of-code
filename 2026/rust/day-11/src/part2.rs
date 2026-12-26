use crate::part1::{
    Condition, ITEM, Instruction, Operation, apply, parse,
};
use itertools::Itertools;

#[tracing::instrument(skip(input))]
pub fn process(input: &str) -> miette::Result<String> {
    let program = parse(input)?;

    Ok(count_locations(&program, ITEM).to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Segment {
    start: i64,
    end: i64,
    locations: i64,
}

fn count_locations(
    program: &[Instruction],
    item: i64,
) -> i64 {
    let reach = furthest_location(program, item);
    let every_location = vec![Segment {
        start: -reach,
        end: reach,
        locations: 1,
    }];

    program
        .iter()
        .fold(
            every_location,
            |segments, instruction| {
                overlay(segments.into_iter().flat_map(
                    |segment| run(instruction, segment),
                ))
            },
        )
        .into_iter()
        .find(|segment| {
            (segment.start..=segment.end).contains(&item)
        })
        .map_or(0, |segment| segment.locations)
}

fn furthest_location(
    program: &[Instruction],
    item: i64,
) -> i64 {
    let furthest_moved: i64 = program
        .iter()
        .map(
            |instruction| match instruction.operation {
                Operation::Add(x)
                | Operation::SubtractFrom(x) => x.abs(),
            },
        )
        .sum();

    item.abs() + furthest_moved
}

fn run(
    instruction: &Instruction,
    segment: Segment,
) -> impl Iterator<Item = Segment> + use<> {
    let (changed, skipped) =
        split(instruction.condition, segment);

    [
        changed
            .map(|part| shift(instruction.operation, part)),
        skipped,
    ]
    .into_iter()
    .flatten()
}

fn split(
    condition: Condition,
    segment: Segment,
) -> (Option<Segment>, Option<Segment>) {
    let up_to = |end: i64| {
        non_empty(Segment {
            end: segment.end.min(end),
            ..segment
        })
    };
    let from = |start: i64| {
        non_empty(Segment {
            start: segment.start.max(start),
            ..segment
        })
    };

    match condition {
        Condition::Always => (Some(segment), None),
        Condition::LessThan(y) => (up_to(y - 1), from(y)),
        Condition::GreaterThan(y) => {
            (from(y + 1), up_to(y))
        }
    }
}

fn non_empty(segment: Segment) -> Option<Segment> {
    (segment.start <= segment.end).then_some(segment)
}

fn shift(
    operation: Operation,
    segment: Segment,
) -> Segment {
    let start = apply(operation, segment.start);
    let end = apply(operation, segment.end);

    Segment {
        start: start.min(end),
        end: start.max(end),
        ..segment
    }
}

fn overlay(
    segments: impl Iterator<Item = Segment>,
) -> Vec<Segment> {
    segments
        .flat_map(|segment| {
            [
                (segment.start, segment.locations),
                (segment.end + 1, -segment.locations),
            ]
        })
        .sorted_unstable()
        .coalesce(|(a, x), (b, y)| {
            if a == b {
                Ok((a, x + y))
            } else {
                Err(((a, x), (b, y)))
            }
        })
        .filter(|&(_, change)| change != 0)
        .scan(0, |locations, (start, change)| {
            *locations += change;
            Some((start, *locations))
        })
        .tuple_windows()
        .filter(|&((_, locations), _)| locations > 0)
        .map(
            |((start, locations), (next, _))| Segment {
                start,
                end: next - 1,
                locations,
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::part1::locate;
    use rstest::rstest;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_process() -> miette::Result<()> {
        assert_eq!("40", process(EXAMPLE)?);
        Ok(())
    }

    #[test]
    fn test_example_locations() -> miette::Result<()> {
        let program = parse(EXAMPLE)?;
        let reach = furthest_location(&program, ITEM);
        let locations = (-reach..=reach)
            .filter(|&id| locate(&program, id) == ITEM)
            .collect_vec();

        assert_eq!(
            vec![
                412, 415, 416, 421, 422, 423, 424, 429,
                430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469,
                470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507
            ],
            locations
        );
        Ok(())
    }

    #[rstest]
    #[case::two_locations(
        "acc = acc + 10 if acc < 5",
        12,
        2
    )]
    #[case::unreachable("acc = acc + 10 if acc > 5", 10, 0)]
    #[case::negative("acc = -4 - acc", 3, 1)]
    fn test_count_locations(
        #[case] program: &str,
        #[case] item: i64,
        #[case] expected: i64,
    ) -> miette::Result<()> {
        assert_eq!(
            expected,
            count_locations(&parse(program)?, item)
        );
        Ok(())
    }
}
