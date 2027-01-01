use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap, VecDeque, btree_map::Entry},
};

use adventofcode2026::lines;
use anyhow::{Context, bail};

type Field = Vec<Vec<u8>>;

const DIRS: [(usize, usize); 4] = [(0, 1), (1, 0), (0, !0), (!0, 0)];

#[derive(Debug)]
struct Map(BTreeMap<u8, (Field, Field)>);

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

fn bfs(field: &Field, start: (usize, usize)) -> BTreeMap<(usize, usize), usize> {
    let mut dist = BTreeMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(v) = queue.pop_front() {
        let d = dist[&v];
        for &delta in &DIRS {
            let ni = v.0.wrapping_add(delta.0);
            let nj = v.1.wrapping_add(delta.1);
            if matches!(field.get(ni).and_then(|r| r.get(nj)), Some(b'.')) {
                if let Entry::Vacant(ent) = dist.entry((ni, nj)) {
                    ent.insert(d + 1);
                    queue.push_back((ni, nj));
                }
            }
        }
    }
    dist
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Dir {
    Right = 0,
    Down,
    Left,
    Up,
}

impl Dir {
    const ALL: [Self; 4] = [Self::Right, Self::Down, Self::Left, Self::Up];
    fn to_coord(self, size: usize) -> (usize, usize) {
        let end = size - 1;
        let mid = size / 2;
        match self {
            Dir::Right => (mid, end),
            Dir::Down => (end, mid),
            Dir::Left => (mid, 0),
            Dir::Up => (0, mid),
        }
    }
    fn to_delta(self) -> (usize, usize) {
        DIRS[self as usize]
    }
    fn opposite(self) -> Self {
        match self {
            Dir::Right => Dir::Left,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Up => Dir::Down,
        }
    }
}

type RoomAdj = [Vec<(Dir, usize)>; 4];

fn mundane_adj(field: &Field) -> RoomAdj {
    let size = field.len();
    Dir::ALL.map(|start| {
        let start_coord = start.to_coord(size);
        let dist = bfs(field, start_coord);
        Dir::ALL
            .iter()
            .filter(|&&e| e != start)
            .filter_map(|&e| Some((e, *dist.get(&e.to_coord(size))?)))
            .collect()
    })
}

type Node = (usize, usize, Dir);

fn dijkstra(field: &Field, lower: &BTreeMap<u8, RoomAdj>, start: Node) -> BTreeMap<Node, usize> {
    let size = field.len();
    let mut dist = BTreeMap::from([(start, 0)]);
    let mut queue = BinaryHeap::from([(Reverse(0), start)]);
    let adj = |v: Node| {
        let (i, j, dir) = v;
        let sub_adj = &lower[&field[i][j]];
        let inner = sub_adj[dir as usize]
            .iter()
            .map(move |&(u, cost)| ((i, j, u), cost));
        let (di, dj) = dir.to_delta();
        let ni = i.wrapping_add(di);
        let nj = j.wrapping_add(dj);
        let outer = (ni < size && nj < size).then(|| ((ni, nj, dir.opposite()), 1));
        inner.chain(outer)
    };
    while let Some((Reverse(d), v)) = queue.pop() {
        if dist[&v] < d {
            continue;
        }
        for (u, c) in adj(v) {
            match dist.entry(u) {
                Entry::Vacant(ent) => {
                    ent.insert(d + c);
                }
                Entry::Occupied(mut ent) => {
                    if *ent.get() <= d + c {
                        continue;
                    }
                    ent.insert(d + c);
                }
            }
            queue.push((Reverse(d + c), u));
        }
    }
    dist
}

fn recursive_adj(field: &Field, lower: &BTreeMap<u8, RoomAdj>) -> RoomAdj {
    let size = field.len();
    Dir::ALL.map(|start| {
        let (i, j) = start.to_coord(size);
        let dist = dijkstra(field, lower, (i, j, start));
        Dir::ALL
            .iter()
            .filter(|&&e| e != start)
            .filter_map(|&e| {
                let (ei, ej) = e.to_coord(size);
                Some((e, *dist.get(&(ei, ej, e))?))
            })
            .collect()
    })
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let map = parse_input(&input)?;
    let mut adj: BTreeMap<u8, RoomAdj> = map
        .0
        .iter()
        .map(|(&k, (_, mun))| (k, mundane_adj(mun)))
        .collect();
    // dbg!(&adj[&b'T']);
    for _ in 0..9 {
        adj = map
            .0
            .iter()
            .map(|(&k, (rec, _))| (k, recursive_adj(rec, &adj)))
            .collect();
    }
    dbg!(&adj[&b'T'][Dir::Left as usize]);
    Ok(())
}
