#!/usr/bin/env cargo +nightly -Zscript
---cargo
[package]
edition = "2024"
[dependencies]
clap = { version = "4.5", features = ["derive", "env"] }
nom = "8"
reqwest = { version = "0.12", features=["blocking"] }
---

use clap::{error::ErrorKind, CommandFactory, Parser};
use nom::{
    bytes::complete::tag, character::complete,
    sequence::preceded, IResult, Parser as NomParser,
};
use reqwest::{blocking::Client, header::COOKIE};
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[clap(version)]
struct Args {
    /// formatted as `day-01`
    #[clap(short, long)]
    day: String,
    #[clap(long)]
    current_working_directory: PathBuf,
    #[clap(long, env = "SESSION", hide_env_values = true)]
    session: String,
}

fn parse_day(input: &str) -> IResult<&str, u32> {
    preceded(tag("day-"), complete::u32).parse(input)
}

fn main() -> Result<(), reqwest::Error> {
    let args = Args::parse();
    let Ok((_, day)) = parse_day(&args.day) else {
        let mut cmd = Args::command();
        cmd.error(
            ErrorKind::ValueValidation,
            format!(
                "day `{}` must be formatted as `day-01`",
                args.day
            ),
        )
        .exit()
    };

    let url = format!(
        "https://adventofcode.com/2026/day/{day}/input"
    );
    println!("sending to `{}`", url);

    let client = Client::new();
    let input_data = client
        .get(url)
        .header(COOKIE, format!("session={}", args.session))
        .send()?
        .error_for_status()?
        .text()?;

    for filename in ["input1.txt", "input2.txt"] {
        let file_path = args
            .current_working_directory
            .join(&args.day)
            .join(filename);
        let mut file = File::create(&file_path)
            .expect("should be able to create a file");

        file.write_all(input_data.as_bytes()).expect(
            "should be able to write to input file",
        );
        println!("wrote {}", file_path.display());
    }

    Ok(())
}
