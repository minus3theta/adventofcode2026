use std::collections::BTreeMap;

use adventofcode2026::lines;

fn main() -> anyhow::Result<()> {
    let input = lines()?
        .iter()
        .map(|l| l.parse())
        .collect::<Result<Vec<u32>, _>>()?;
    let mut popl = BTreeMap::new();
    for &x in &input {
        *popl.entry(x).or_insert(0) += 1;
    }
    let mut popl = popl.into_iter().collect::<Vec<_>>();
    popl.sort_by_key(|&(_, p)| std::cmp::Reverse(p));
    let ans: u32 = popl.iter().take(3).map(|&(x, _)| x).product();
    println!("{ans}");
    Ok(())
}
