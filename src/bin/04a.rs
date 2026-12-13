use itertools::Itertools;

use adventofcode2026::lines;

fn shortest_cycle(s: &str) -> usize {
    for cycle in 1_usize.. {
        if (0..=cycle).all(|offset| {
            s.chars()
                .skip(offset)
                .step_by(cycle)
                .filter(|&c| c != '?')
                .all_equal()
        }) {
            return cycle;
        }
    }
    unreachable!();
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let ans = input
        .iter()
        .map(|l| shortest_cycle(l.as_ref()))
        .sum::<usize>();
    println!("{ans}");
    Ok(())
}
