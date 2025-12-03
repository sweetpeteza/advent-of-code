use std::fmt::Display;

use miette::miette;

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

                    let multiple_turns = match steps {
                        Ok(_) => true,
                        Err(_) => false,
                    };

                    let loc = match (dir, steps) {
                        (Ok(d), Ok(s)) => {
                            match multiple_turns {
                                true => {
                                    Ok(spin(&d, &s, &curr))
                                }
                                false => {
                                    let mut steps_left = s;
                                    let mut pos = curr;
                                    while steps_left > 0 {
                                        let steps_move = match steps_left {
                                            x if x < 99 => steps_left,
                                            _ => 99
                                        };

                                        pos = spin(
                                            &d, &steps_move, &curr,
                                        );
                                        steps_left -= 99;
                                    }

                                    Ok(pos)
                                }
                            }
                        }
                        _ => Err(miette!("Borked")),
                    };

                    if let Ok(num) = loc
                        && num == 0
                    {
                        points_to_zero += 1;
                    }

                    loc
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
) -> i32 {
    let mut new_pos = *current_pos;
    match dir {
        Direction::Left => {
            for _ in 0..*steps {
                new_pos = new_pos - 1;
                if new_pos == -1 {
                    new_pos = 99;
                }
            }
        }
        Direction::Right => {
            for _ in 0..*steps {
                new_pos = new_pos + 1;
                if new_pos == 100 {
                    new_pos = 0;
                }
            }
        }
    }
    new_pos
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
        assert_eq!("3", process(input)?);
        Ok(())
    }

    #[test_log::test]
    fn roll_over_left() -> miette::Result<()> {
        let res = spin(&Direction::Left, &1, &0);
        assert_eq!(99, res);
        Ok(())
    }

    #[test_log::test]
    fn roll_over_right() -> miette::Result<()> {
        let res = spin(&Direction::Right, &1, &99);
        assert_eq!(0, res);
        Ok(())
    }
}
