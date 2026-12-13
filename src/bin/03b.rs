use std::collections::HashSet;

use adventofcode2026::lines;

fn main() -> anyhow::Result<()> {
    let hashes = lines()?
        .iter()
        .enumerate()
        .flat_map(|(y, r)| {
            r.chars()
                .enumerate()
                .filter_map(move |(x, c)| (c == '#').then_some((x, y)))
        })
        .collect::<HashSet<_>>();
    let mut ans = 0;
    for &p in &hashes {
        for &q in &hashes {
            if p == q {
                continue;
            }
            let dx = q.0.wrapping_sub(p.0);
            let dy = q.1.wrapping_sub(p.1);
            let vx = dy.wrapping_neg();
            let vy = dx;
            let r = (p.0.wrapping_add(vx), p.1.wrapping_add(vy));
            let s = (r.0.wrapping_add(dx), r.1.wrapping_add(dy));
            if hashes.contains(&r) && hashes.contains(&s) {
                ans += 1;
            }
        }
    }
    let ans = ans / 4;
    println!("{ans}");
    Ok(())
}
