use adventofcode2026::lines;

fn main() -> anyhow::Result<()> {
    let input = lines()?.into_iter().next().unwrap();
    let l = input.len();
    let dist = l * 6 - 5;
    println!("{dist}");
    Ok(())
}
