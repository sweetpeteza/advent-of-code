# Advent of Code

One folder per year, one Rust workspace per year, one crate per day. 2026 is the reference
year. Copy its layout and match its style.

## First session of the season

1. Ask one question that settles these for the whole season, then record the answers under
   "Season settings" below and stop asking:
   - May I submit answers myself?
   - May I commit and push to `main` after each accepted part?
   - Should I replace an accepted solution with a faster one? (See "Faster versions".)
   - Notes and an explainer page for each day, or only on request?
2. Create the year from the last one: copy `justfile`, `rustfmt.toml`, `scripts/`,
   `daily-template/` and `Cargo.toml` (without its day members). Change the year in
   `scripts/get-aoc-input.rs`, where it is hard-coded in the URL.
3. Check the token in `<year>/rust/.env` by fetching one input. Never print or commit it.
4. Check which days are unlocked. If there are two or more, offer the swarm straight away.

### Season settings

Not set. Until they are, ask before submitting, committing or pushing.

## A day, start to finish

Do every step without being asked, within the season settings. "Next day" means all of it.

1. `just create day-NN`.
2. Read the puzzle page before forming any view of the rules. Part 1 is public. Part 2 needs
   a logged-in session. If the page can't be read, ask for the text. Never guess the rules
   from the input: in 2026 that gave five wrong totals for day 2.
3. Turn every example on the page into a test. Then solve it.
4. Check the real answer a second way, with a throwaway Python script that uses a different
   method. Submit only when both agree.
5. Submit once. Confirm the form's `level` first, and leave a few seconds between submissions.
6. Commit as `day N - part P`.
7. Repeat for part 2. Then do the faster-version step, the notes and the page, in that order.

The last day has no part 2 puzzle. Delete its `part2` module, bin and bench. Leave the final
button for the user.

## Code

- Parse with nom from the first commit. `parse` lives in `part1.rs`, returns
  `miette::Result<T>`, and part 2 reuses it. Use `all_consuming`, so a bad line is an error and
  not a short read. `2026/rust/day-11/src/part1.rs` is a good model.
- Moving to nom more than doubled day 4's time. `is_a` checking each character against a list is the
  likely cause, though nobody profiled it.
- Prefer itertools and pure functions. No comments in the Rust.
- Reach for bytes and hand-written loops only when the faster-version rule says so.

## Faster versions

Once a part is accepted, list its slow spots. If it takes over 1 ms, benchmark one to four
alternatives in a scratch crate. Copy `tools/bench-template/` to the scratchpad and replace `NN` and
`YEAR_DIR`. It asserts that every variant gives the current solution's answer before it times them.

Adopt the best one in the same session if all three hold. Otherwise say why in `NOTES.md`.

- It is at least 3x faster.
- It is about as easy to read.
- It works for any valid input, not only this one.

By that rule 2026 left some wins unused: day 3 part 2 (30.9 to 2.5 ms), day 5 part 2 (2.8 to
0.62 ms) and day 10 part 2 (179 to 21.5 ms) are worth another look. Day 12's 56.7 to 0.66 ms
fails the last test, because it assumes a single route.

Timing rules:

- Finish the code first, then benchmark, then write notes and pages. Changing the parser after
  the notes were written made six days' timings stale.
- Time them with `python3 tools/timings.py <bench binary> timings.json`. It does three runs and keeps
  the middle one. Run one day at a time. Look at the top processes first and say what was running.
- Give the alternatives the same parser as the solution, or say that they differ.
- Try rayon only when the work takes milliseconds. Below that it was usually slower.

## Swarm

Eight days took under 15 minutes in 2026, against about 22 minutes of work for four days done one by one.

- One agent, one worktree and one `day-NN` folder per day. Scaffold every day on `main` first, so
  that agents never touch the workspace files.
- Give agents distinct names when you start them. They can't be renamed later.
- Put the "A day" and "Code" sections in the shared brief. Agents solve, test and cross-check.
  They don't submit, use the logged-in browser, or time anything.
- Tell agents to stop any exploratory run after 30 seconds and to limit its memory. One used 10 GB.
- The main session submits, merges, then runs the whole workspace's tests, clippy and every
  accepted answer again before pushing.

## Explainer pages

- Build pages with `tools/kit.py`: `page`, `section`, `answers`, `hbars`, `columns`, `svg`, `timings`.
- Publish to `~/artifacts/advent-of-code/` as `aoc-YYYY-day-N.html`, one page per day. Give the 2026 pages a look for style.
- Build `index.html` with `python3 tools/index.py days.json index.html` as days are finished.
  `days.json` holds answers, so keep it out of this public repo. Its format is
  `{"year": 2027, "days": [{"day", "name", "summary", "part1", "part2", "href"}]}`.
- Order: answers, what the puzzle asks, how each part works, what could be faster. Part 1 is blue
  and part 2 is orange. Draw from the real input, and assert that the drawing gives the answer.
- System Python is 3.9. Don't nest the same quotes or use backslashes inside f-string braces.
- Take screenshots with `tools/shot.sh /abs/page.html out.png light 5000`, then again with `dark`. It
  uses headless Chrome with its own profile, 390px wide, and needs Pillow. Don't use the
  logged-in browser, which can't write outside the repo anyway.

## Commands

Run these from `<year>/rust`.

- `cargo nextest run --workspace` and `cargo clippy --workspace --all-targets`
- `just test day-NN part1`, `just get-input day-NN`
- Send `cargo` and `just` output to a file and check the exit status. A hook blocks pipes.
- The shell is zsh. It doesn't split unquoted variables in `for` loops, and its `echo` expands `\n`.
