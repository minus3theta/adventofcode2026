use std::collections::{BTreeMap, VecDeque};

use anyhow::Context;

use adventofcode2026::lines;

fn parse_line(l: &str) -> anyhow::Result<(i32, Vec<i32>)> {
    let (h, t) = l.split_once('-').context("no hyphen found")?;
    let h = h.parse()?;
    let t = t
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((h, t))
}

fn bfs(adj: &BTreeMap<i32, Vec<i32>>, start: i32) -> BTreeMap<i32, i32> {
    let mut dist = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(v) = queue.pop_front() {
        let &d = &dist[&v];
        for &u in &adj[&v] {
            if dist.contains_key(&u) {
                continue;
            }
            dist.insert(u, d + 1);
            queue.push_back(u);
        }
    }
    dist
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let mut adj = BTreeMap::new();
    for l in &input {
        let (v, us) = parse_line(l)?;
        for &u in &us {
            adj.entry(v).or_insert_with(Vec::new).push(u);
            adj.entry(u).or_insert_with(Vec::new).push(v);
        }
    }
    let mut dists = adj
        .iter()
        .filter_map(|(&v, e)| (e.len() == 2).then_some(v))
        .map(|v| bfs(&adj, v));
    let mut dist = dists.next().context("no corner")?;
    for new_dist in dists {
        dist = dist
            .into_iter()
            .filter(|&(v, d)| new_dist[&v] == d)
            .collect();
    }
    dbg!(&dist);

    Ok(())
}
