use adventofcode2026::lines;

const FIELD: &str = "roygbv";
const N: usize = FIELD.len();

fn main() -> anyhow::Result<()> {
    let input = lines()?.into_iter().next().unwrap();
    let mut dist = 0;
    for c in input.chars() {
        let loc = FIELD.find(c).unwrap();
        let step = (N + loc - dist % N - 1) % N + 1;
        dist += step;
    }
    println!("{dist}");
    Ok(())
}
