use std::{collections::BTreeSet, str::FromStr};

use adventofcode2026::lines;
use anyhow::{Context, bail};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Op {
    Add(i64),
    Sub(i64),
}

impl FromStr for Op {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(v) = s.strip_prefix("acc + ") {
            Ok(Self::Add(v.parse()?))
        } else if let Some(v) = s.strip_suffix(" - acc") {
            Ok(Self::Sub(v.parse()?))
        } else {
            bail!("invalid op: {s}")
        }
    }
}

impl Op {
    fn inverse(&self, y: i64) -> i64 {
        match self {
            &Op::Add(v) => y - v,
            &Op::Sub(v) => v - y,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cond {
    Always,
    Gt(i64),
    Lt(i64),
}

impl FromStr for Cond {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.split_once(' ') {
            Some((">", v)) => Ok(Cond::Gt(v.parse()?)),
            Some(("<", v)) => Ok(Cond::Lt(v.parse()?)),
            _ => bail!("invalid condition: {s}"),
        }
    }
}

impl Cond {
    fn satisfy(&self, x: i64) -> bool {
        match self {
            &Cond::Always => true,
            &Cond::Gt(v) => x > v,
            &Cond::Lt(v) => x < v,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Inst(Op, Cond);

impl FromStr for Inst {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_prefix("acc = ").context("expected `acc = `")?;
        let (o, i) = if let Some((o, i)) = s.split_once(" if acc ") {
            (o.parse()?, i.parse()?)
        } else {
            (s.parse()?, Cond::Always)
        };
        Ok(Inst(o, i))
    }
}

impl Inst {
    fn inverse(&self, y: i64) -> impl Iterator<Item = i64> {
        let mut inv = vec![];
        if !self.1.satisfy(y) {
            inv.push(y);
        }
        let x = self.0.inverse(y);
        if self.1.satisfy(x) {
            inv.push(x);
        }
        inv.into_iter()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range(i64, i64);

impl Range {
    fn unite(self, other: Self) -> Vec<Self> {
        let Self(l1, r1) = self;
        let Self(l2, r2) = other;
        if l2 <= r1 + 1 || l1 <= r2 + 1 {
            vec![Self(l1.min(l2), r1.max(r2))]
        } else {
            vec![self, other]
        }
    }
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let insts = input
        .iter()
        .map(|l| l.parse())
        .collect::<Result<Vec<Inst>, _>>()?;
    let mut candidates = BTreeSet::from([2026]);
    for &i in insts.iter().rev() {
        dbg!(i, candidates.len());
        let inv = candidates.into_iter().flat_map(|y| i.inverse(y)).collect();
        candidates = inv;
    }
    println!("{}", candidates.len());
    Ok(())
}
