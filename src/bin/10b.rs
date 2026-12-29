use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use adventofcode2026::lines;
use itertools::Itertools;

fn solve(field: &[String]) -> usize {
    let field = field.iter().map(|l| l.as_bytes()).collect_vec();
    let find_targets = |target: u8| {
        field
            .iter()
            .enumerate()
            .flat_map(|(i, &row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(j, &c)| (c == target).then_some((i, j)))
            })
            .collect_vec()
    };
    let height = field.len();
    let width = field[0].len();
    let mut dist_from_shelter = vec![vec![None; width]; height];
    let shelters = find_targets(b'S');
    for &s in &shelters {
        shortest_path(&field, &mut dist_from_shelter, s);
    }
    let robots = find_targets(b'@');
    a_star(&field, robots)
}

const DIRS: [(usize, usize); 4] = [(0, 1), (1, 0), (0, !0), (!0, 0)];

fn shortest_path(field: &[&[u8]], dist: &mut Vec<Vec<Option<usize>>>, start: (usize, usize)) {
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some((i, j)) = queue.pop_front() {
        let d = dist[i][j].unwrap();
        for &(di, dj) in &DIRS {
            let ni = i.wrapping_add(di);
            let nj = j.wrapping_add(dj);
            if field[ni][nj] != b'#' && dist[ni][nj].is_none() {
                dist[ni][nj] = Some(d + 1);
                queue.push_back((ni, nj));
            }
        }
    }
}

fn estimate(dist_from_shelter: &Vec<Vec<Option<usize>>>, ps: &Vec<(usize, usize)>) -> usize {
    ps.iter()
        .map(|&(i, j)| dist_from_shelter[i][j].unwrap())
        .max()
        .unwrap()
}

fn a_star(field: &[&[u8]], start: Vec<(usize, usize)>) -> usize {
    let mut dist = BTreeMap::new();
    dist.insert(start.clone(), 0);
    let mut queue = BinaryHeap::from([(Reverse(0), start)]);
    while let Some((Reverse(d), ps)) = queue.pop() {
        let d0 = dist[&ps];
        if d > d0 {
            continue;
        }
        for &(di, dj) in &DIRS {
            let qs = ps
                .iter()
                .map(|&(i, j)| {
                    let ni = i.wrapping_add(di);
                    let nj = j.wrapping_add(dj);
                    if field[ni][nj] == b'#' {
                        (i, j)
                    } else {
                        (ni, nj)
                    }
                })
                .collect_vec();
            if qs.iter().all(|&(ni, nj)| field[ni][nj] == b'S') {
                return dbg!(d + 1);
            }
            use std::collections::btree_map::Entry;
            if let Entry::Vacant(e) = dist.entry(qs.clone()) {
                e.insert(d + 1);
                queue.push((Reverse(d + 1), qs));
            }
        }
    }
    unreachable!()
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let input = input.split(|l| l.is_empty()).collect::<Vec<_>>();
    let ans: usize = input.iter().map(|f| solve(f)).product();
    println!("{ans}");
    Ok(())
}
