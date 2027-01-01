use std::collections::{BTreeMap, VecDeque, btree_map::Entry};

use adventofcode2026::lines;
use anyhow::{Context, bail};

type Field = Vec<Vec<u8>>;

const DIRS: [(usize, usize); 4] = [(0, 1), (1, 0), (0, !0), (!0, 0)];

#[derive(Debug)]
struct Map(BTreeMap<u8, (Field, Field)>);

impl Map {
    fn get_cell(&self, key: u8, level: usize, row: usize, col: usize) -> Option<u8> {
        let (rec, mun) = &self.0[&key];
        if level == 0 {
            mun.get(row)?.get(col).copied()
        } else {
            let size = rec.len();
            let k = *rec.get(row / size)?.get(col / size)?;
            self.get_cell(k, level - 1, row % size, col % size)
        }
    }
}

fn parse_input(input: &[String]) -> anyhow::Result<Map> {
    fn to_field(ls: &[String]) -> Field {
        ls.iter().map(|l| l.as_bytes().to_vec()).collect()
    }
    let mut iter = input.split(|l| l.is_empty());
    let mut ret = BTreeMap::new();
    while let Some(head) = iter.next() {
        if head.is_empty() {
            continue;
        }
        let &[ref head] = head else {
            bail!("Header has multiple lines");
        };
        let id = head.trim_prefix("Room \"").trim_suffix("\":");
        let &[id] = id.as_bytes() else {
            bail!("Failed to parse header");
        };
        let recursive = iter.next().context("Unexpected EOF")?;
        let mundane = iter.next().context("Unexpected EOF")?;
        ret.insert(id, (to_field(recursive), to_field(mundane)));
    }
    Ok(Map(ret))
}

fn bfs(
    map: &Map,
    root: u8,
    level: usize,
    start: (usize, usize),
) -> BTreeMap<(usize, usize), usize> {
    let mut dist = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(v) = queue.pop_front() {
        let d = dist[&v];
        for &delta in &DIRS {
            let ni = v.0.wrapping_add(delta.0);
            let nj = v.1.wrapping_add(delta.1);
            if matches!(map.get_cell(root, level, ni, nj), Some(b'.')) {
                if let Entry::Vacant(ent) = dist.entry((ni, nj)) {
                    ent.insert(d + 1);
                    queue.push_back((ni, nj));
                }
            }
        }
    }
    dist
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let map = parse_input(&input)?;
    let end = 19 * 19 - 1;
    for k in map.0.keys().cloned() {
        let dist = bfs(&map, k, 1, (19 * 9 + 9, 0));
        for (&p, &d) in &dist {
            if p.0 == 0 || p.0 == end || p.1 == 0 || p.1 == end {
                eprintln!("{}: ({}, {}) => {d}", k as char, p.0, p.1);
            }
        }
    }
    Ok(())
}
