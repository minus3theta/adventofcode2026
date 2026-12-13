use adventofcode2026::lines;

fn main() -> anyhow::Result<()> {
    let input: Vec<Vec<_>> = lines()?.iter().map(|l| l.chars().collect()).collect();

    let mut ans = 0;
    for (y1, r1) in input.iter().enumerate() {
        for (h, r2) in input.iter().skip(y1 + 1).enumerate() {
            let h = h + 1;
            for (x, (&c1, &c2)) in r1.iter().zip(r2.iter()).enumerate() {
                if c1 == '#'
                    && c2 == '#'
                    && r1.get(x + h) == Some(&'#')
                    && r2.get(x + h) == Some(&'#')
                {
                    ans += 1;
                }
            }
        }
    }
    println!("{ans}");
    Ok(())
}
