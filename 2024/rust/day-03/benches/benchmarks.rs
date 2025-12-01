use day_03::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn part1() {
    part1::process(divan::black_box(include_str!(
        "../input1.txt",
    )))
    .unwrap();
}

#[divan::bench]
<<<<<<< HEAD
=======
fn part1_inline() {
    part1_inline::process(divan::black_box(include_str!(
        "../input1.txt",
    )))
    .unwrap();
}

#[divan::bench]
fn part1_inline_find() {
    part1_inline_find::process(divan::black_box(
        include_str!("../input1.txt",),
    ))
    .unwrap();
}

#[divan::bench]
>>>>>>> 860e903fa81d85e7f28676923774b50677e311ab
fn part2() {
    part2::process(divan::black_box(include_str!(
        "../input2.txt",
    )))
    .unwrap();
<<<<<<< HEAD
}
=======
}
>>>>>>> 860e903fa81d85e7f28676923774b50677e311ab
