use std::collections::{BTreeMap, BTreeSet};

use adventofcode2026::lines;
use anyhow::Context;
use num::{One, complex::ComplexFloat};

#[derive(Debug, Eq, PartialEq, Clone)]
enum Info<T> {
    Exact(i32, i32),
    From(i32, i32, T),
    Between(T, T),
}

impl<T> Info<T> {
    fn fmap<U>(&self, f: impl Fn(&T) -> U) -> Info<U> {
        match self {
            &Info::Exact(x, y) => Info::Exact(x, y),
            &Info::From(x, y, ref v) => Info::From(x, y, f(v)),
            Info::Between(u, v) => Info::Between(f(u), f(v)),
        }
    }
}

fn parse_line(l: &str) -> anyhow::Result<(String, Info<String>)> {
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

type Coord = num::Complex<f64>;

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let info = input
        .iter()
        .map(|l| parse_line(l))
        .collect::<Result<Vec<_>, _>>()?;
    let mut names = BTreeSet::new();
    for (name, i) in &info {
        names.insert(name.clone());
        match i {
            Info::From(_, _, v) => {
                names.insert(v.clone());
            }
            Info::Between(u, v) => {
                names.insert(u.clone());
                names.insert(v.clone());
            }
            _ => (),
        }
    }
    let names = names
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n, i))
        .collect::<BTreeMap<_, _>>();
    let info = info
        .into_iter()
        .map(|(n, i)| (names[&n], i.fmap(|j| names[j])))
        .collect::<Vec<_>>();
    dbg!(info.len(), names.len());
    let mut mat = nalgebra::DMatrix::<Coord>::zeros(info.len(), names.len());
    let mut rhs = nalgebra::DVector::<Coord>::zeros(info.len());
    for (row, &(v, ref i)) in info.iter().enumerate() {
        match i {
            &Info::Exact(x, y) => {
                mat[(row, v)] = Coord::one();
                rhs[row] = Coord::new(x.into(), y.into());
            }
            &Info::From(x, y, u) => {
                mat[(row, v)] = Coord::one();
                mat[(row, u)] = Coord::new(-1.0, 0.0);
                rhs[row] = Coord::new(x.into(), y.into());
            }
            &Info::Between(p, q) => {
                mat[(row, v)] = Coord::new(-2.0, 0.0);
                mat[(row, p)] = Coord::one();
                mat[(row, q)] = Coord::one();
            }
        }
    }
    let solution = mat.svd(true, true).solve(&rhs, 1e-6).unwrap();
    dbg!(&solution[names["SHOVEL"]]);
    let x = dbg!(&solution[names["X"]]);
    println!("{},{}", x.re().round() as i64, x.im().round() as i64);

    Ok(())
}
