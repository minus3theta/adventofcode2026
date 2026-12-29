use std::str::FromStr;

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
    fn run(&self, x: i64) -> i64 {
        match self {
            &Op::Add(v) => x + v,
            &Op::Sub(v) => v - x,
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
    fn run(&self, x: i64) -> i64 {
        if self.1.satisfy(x) { self.0.run(x) } else { x }
    }
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let insts = input
        .iter()
        .map(|l| l.parse())
        .collect::<Result<Vec<Inst>, _>>()?;
    let mut acc = 2026;
    for &i in &insts {
        acc = i.run(acc);
    }
    println!("{acc}");
    Ok(())
}
