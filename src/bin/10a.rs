use std::collections::VecDeque;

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
    let robots = find_targets(b'@');
    robots.iter().map(|&r| shortest_path(&field, r)).sum()
}

const DIRS: [(usize, usize); 4] = [(0, 1), (1, 0), (0, !0), (!0, 0)];

fn shortest_path(field: &[&[u8]], start: (usize, usize)) -> usize {
    let height = field.len();
    let width = field[0].len();
    let mut dist = vec![vec![None; width]; height];
    dist[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);
    while let Some((i, j)) = queue.pop_front() {
        let d = dist[i][j].unwrap();
        for &(di, dj) in &DIRS {
            let ni = i.wrapping_add(di);
            let nj = j.wrapping_add(dj);
            if field[ni][nj] == b'S' {
                return d + 1;
            }
            if field[ni][nj] != b'#' && dist[ni][nj].is_none() {
                dist[ni][nj] = Some(d + 1);
                queue.push_back((ni, nj));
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
