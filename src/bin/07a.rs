use std::collections::BTreeMap;

use adventofcode2026::lines;
use anyhow::Context;

#[derive(Debug, Eq, PartialEq, Clone)]
enum Info {
    Exact(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

impl Info {
    fn extract(&self, known: &BTreeMap<String, (i32, i32)>) -> Option<(i32, i32)> {
        match self {
            &Info::Exact(x, y) => Some((x, y)),
            &Info::From(dx, dy, ref v) => known.get(v).map(|&(x, y)| (x + dx, y + dy)),
            Info::Between(u, v) => {
                if let (Some((x1, y1)), Some((x2, y2))) = (known.get(u), known.get(v)) {
                    Some(((x1 + x2) / 2, (y1 + y2) / 2))
                } else {
                    None
                }
            }
        }
    }
}

fn parse_line(l: &str) -> anyhow::Result<(String, Info)> {
    let (name, info) = l.split_once(" is ").context("`is` not found")?;
    let info = info.split_ascii_whitespace().collect::<Vec<_>>();
    let info = match info[0] {
        "at" => {
            let xy = info[1]
                .split(',')
                .map(str::parse)
                .collect::<Result<Vec<i32>, _>>()?;
            Info::Exact(xy[0], xy[1])
        }
        "between" => Info::Between(info[1].to_owned(), info[3].to_owned()),
        s => {
            let xy = s
                .split(',')
                .map(str::parse)
                .collect::<Result<Vec<i32>, _>>()?;
            Info::From(xy[0], xy[1], info[2].to_owned())
        }
    };
    Ok((name.to_owned(), info))
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let mut info = input
        .iter()
        .map(|l| parse_line(l))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let mut known = BTreeMap::new();
    while !info.is_empty() {
        let l = info.len();
        let mut next = BTreeMap::new();
        for (name, i) in info {
            if let Some(p) = i.extract(&known) {
                known.insert(name, p);
            } else {
                next.insert(name, i);
            }
        }
        if next.len() == l {
            break;
        }
        info = next;
    }
    let &(x, y) = known.get("SHOVEL").context("SHOVEL location is unknown")?;
    println!("{x},{y}");

    Ok(())
}
