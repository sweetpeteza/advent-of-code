const INPUT: &str =
    include_str!("YEAR_DIR/day-NN/input1.txt");

fn p1_current(input: &str) -> String {
    day_NN::part1::process(input).unwrap()
}

fn p2_current(input: &str) -> String {
    day_NN::part2::process(input).unwrap()
}

macro_rules! variants {
    ($($name:ident),*) => {
        fn check() {
            $(
                let current = if stringify!($name).starts_with("p1") {
                    p1_current(INPUT)
                } else {
                    p2_current(INPUT)
                };
                assert_eq!(current, $name(INPUT), stringify!($name));
            )*
            println!("all variants agree");
        }

        mod timed {
            $(
                #[divan::bench(sample_count = 100)]
                fn $name() -> String {
                    super::$name(divan::black_box(super::INPUT))
                }
            )*
        }
    };
}

variants!(p1_current, p2_current);

fn main() {
    check();
    if std::env::args().any(|arg| arg == "--bench") {
        divan::main();
    }
}
