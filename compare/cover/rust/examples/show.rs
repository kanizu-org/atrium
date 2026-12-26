//! Cleans every set of areas in a text file and prints what comes out, to compare versions.
//!
//! A set is a list of whole numbers: `max_gap`, the rule (0 for `First`, 1 for `Smallest`, 2 for
//! `Largest`), how many points, rings and areas there are, then the points, `ring_ends` and
//! `area_ends`.

use std::io::Write;
use std::time::Instant;

use marrow_cover::{
    CleanCover, CoverOptions, CoverProblem, GridPoint, OverlapRule, cover_check, cover_clean,
};

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let path = std::env::args().nth(1).ok_or("give the path of a file")?;
    let text = std::fs::read_to_string(path)?;
    let mut numbers = text.split_ascii_whitespace().map(str::parse::<i64>);
    let mut next = move || numbers.next().transpose();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let mut time = std::time::Duration::ZERO;
    let mut case = 0;
    while let Some(max_gap) = next()? {
        let mut some = || next()?.ok_or_else(|| Failure::from("it ends too soon"));
        let overlaps = [OverlapRule::First, OverlapRule::Smallest, OverlapRule::Largest][some()? as usize];
        let options = CoverOptions { max_gap, overlaps };
        let (count, rings, areas) = (some()?, some()?, some()?);
        let mut points = Vec::new();
        for _ in 0..count {
            points.push(GridPoint { x: some()? as i32, y: some()? as i32 });
        }
        let mut list = |length: i64| (0..length).map(|_| Ok(some()? as usize)).collect::<Result<Vec<_>, Failure>>();
        let (ring_ends, area_ends) = (list(rings)?, list(areas)?);

        writeln!(out, "set {case}")?;
        case += 1;
        let start = Instant::now();
        let result = cover_clean(&points, &ring_ends, &area_ends, options);
        time += start.elapsed();
        match result {
            Ok(clean) => {
                show(&mut out, &clean)?;
                let found = cover_check(&points, &ring_ends, &area_ends, max_gap)?;
                let as_checked = found.len() == clean.problems.len()
                    && found.iter().zip(&clean.problems).all(|(a, b)| {
                        let same = CoverProblem { given_to: Vec::new(), ..b.clone() };
                        *a == same
                    });
                writeln!(out, "check {as_checked}")?;
                show_again(&mut out, &clean, options)?;
            }
            Err(error) => writeln!(out, "error {error}")?,
        }
    }
    eprintln!("{case} sets, {:.3} s", time.as_secs_f64());
    Ok(())
}

fn show(out: &mut impl Write, clean: &CleanCover) -> std::io::Result<()> {
    for p in &clean.problems {
        write!(out, "{:?} {} {} {}:", p.kind, p.double_area, p.at.x, p.at.y)?;
        for area in &p.areas {
            write!(out, " {area}")?;
        }
        write!(out, " to")?;
        for area in &p.given_to {
            write!(out, " {area}")?;
        }
        writeln!(out)?;
    }
    write!(out, "points")?;
    for p in &clean.points {
        write!(out, " {} {}", p.x, p.y)?;
    }
    write!(out, "\nring_ends")?;
    for end in &clean.ring_ends {
        write!(out, " {end}")?;
    }
    write!(out, "\narea_ends")?;
    for end in &clean.area_ends {
        write!(out, " {end}")?;
    }
    writeln!(out)
}

/// Cleans the areas that came out once more. Those that lost everything are left out.
fn show_again(out: &mut impl Write, clean: &CleanCover, options: CoverOptions) -> Result<(), Failure> {
    let mut area_ends = clean.area_ends.clone();
    area_ends.dedup();
    area_ends.retain(|&end| end > 0);
    let again = cover_clean(&clean.points, &clean.ring_ends, &area_ends, options)?;
    let same = again.points == clean.points
        && again.ring_ends == clean.ring_ends
        && again.area_ends == area_ends;
    writeln!(out, "again {same} {}", again.problems.len())?;
    Ok(())
}
