use std::fmt::Display;

use miette::miette;
use tracing::trace;

const STARTING_POSITION: i32 = 50;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut points_to_zero = 0;

    let _ = input
        .lines()
        .fold(
            Ok(STARTING_POSITION),
            |acc, line| match acc {
                Ok(curr) => {
                    let dir = match &line {
                        str if str.starts_with("L") => {
                            Ok(Direction::Left)
                        }
                        str if str.starts_with("R") => {
                            Ok(Direction::Right)
                        }
                        _ => Err(miette!("No direction")),
                    };

                    let steps = line[1..].parse::<i32>();

                    let loc = match (dir, steps) {
                        (Ok(d), Ok(s)) => {
                            Ok(spin(&d, &s, &curr))
                        }
                        _ => Err(miette!("Borked")),
                    };

                    if let Ok((pos, roll_overs)) = loc {
                        points_to_zero += roll_overs;
                    }

                    match loc {
                        Ok((pos, _)) => Ok(pos),
                        Err(e) => Err(e),
                    }
                }
                Err(e) => Err(e),
            },
        )
        .map(|r| r.to_string());

    Ok(points_to_zero.to_string())
}

#[derive(Debug, Clone)]
enum Direction {
    Left,
    Right,
}

impl Display for Direction {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        match &self {
            Direction::Left => write!(f, "Left"),
            Direction::Right => write!(f, "Right"),
        }
    }
}

fn spin(
    dir: &Direction,
    steps: &i32,
    current_pos: &i32,
) -> (i32, u32) {
    let mut new_pos = *current_pos;
    let mut roll_overs = 0;
    match dir {
        Direction::Left => {
            for _ in 0..*steps {
                new_pos = new_pos - 1;
                if new_pos == -1 {
                    new_pos = 99;
                    roll_overs += 1;
                }
            }
            if new_pos == 0 && roll_overs > 0 {
                roll_overs -= 1;
            }
        }
        Direction::Right => {
            for _ in 0..*steps {
                new_pos = new_pos + 1;
                if new_pos == 100 {
                    new_pos = 0;
                    roll_overs += 1;
                }
            }
            if new_pos == 99 && roll_overs > 0 {
                roll_overs -= 1;
            }
        }
    }

    println!(
        "Spun from {} to {} going {:?} {} steps with {} roll overs",
        current_pos,
        new_pos,
        dir,
        steps,
        roll_overs
    );

    (new_pos, roll_overs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_log::test]
    fn test_process() -> miette::Result<()> {
        let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
        assert_eq!("6", process(input)?);
        Ok(())
    }

    #[test_log::test]
    fn roll_over_left() -> miette::Result<()> {
        let (res, roll_overs) =
            spin(&Direction::Left, &1, &0);
        assert_eq!(99, res);
        assert_eq!(1, roll_overs);
        Ok(())
    }

    #[test_log::test]
    fn roll_over_right() -> miette::Result<()> {
        let (res, roll_overs) =
            spin(&Direction::Right, &1, &99);
        assert_eq!(0, res);
        assert_eq!(1, roll_overs);
        Ok(())
    }

    //Be careful: if the dial were pointing at 50, a single rotation like R1000 would cause the dial to point at 0 ten times before returning back to 50!
    #[test_log::test]
    fn multiple_roll_overs() -> miette::Result<()> {
        let (res, roll_overs) =
            spin(&Direction::Right, &1000, &50);
        assert_eq!(50, res);
        assert_eq!(10, roll_overs);
        Ok(())
    }
}
