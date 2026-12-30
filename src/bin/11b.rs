use std::str::FromStr;

use adventofcode2026::lines;
use anyhow::{Context, bail};
use itertools::Itertools;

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
    fn inverse(&self, range: Range) -> Range {
        match self {
            &Op::Add(v) => Range(range.0 - v, range.1 - v),
            &Op::Sub(v) => Range(v - range.1, v - range.0),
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
    fn filter(&self, range: Range) -> Option<Range> {
        match self {
            &Cond::Always => Some(range),
            &Cond::Gt(v) => Range(range.0.max(v + 1), range.1).validate(),
            &Cond::Lt(v) => Range(range.0, range.1.min(v - 1)).validate(),
        }
    }
    fn filter_not(&self, range: Range) -> Option<Range> {
        match self {
            &Cond::Always => None,
            &Cond::Gt(v) => Range(range.0, range.1.min(v)).validate(),
            &Cond::Lt(v) => Range(range.0.max(v), range.1).validate(),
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
    fn inverse(&self, range: Range) -> Vec<Range> {
        let unapplied = self.1.filter_not(range);
        let applied = self.1.filter(self.0.inverse(range));
        unapplied.into_iter().chain(applied).collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range(i64, i64);

impl Range {
    fn merge(v: &[Self]) -> Vec<Self> {
        let mut events = v
            .into_iter()
            .flat_map(|&Range(l, r)| [(l, false), (r + 1, true)].into_iter())
            .collect_vec();
        events.sort();
        let mut dup = 0;
        let mut ret = vec![];
        let mut l = 0;
        for (x, close) in events {
            if !close {
                dup += 1;
                if dup == 1 {
                    l = x;
                }
            } else {
                dup -= 1;
                if dup == 0 {
                    ret.push(Self(l, x - 1));
                }
            }
        }
        ret
    }
    fn validate(self) -> Option<Self> {
        (self.0 <= self.1).then_some(self)
    }
    fn count(self) -> i64 {
        self.1 - self.0 + 1
    }
}

#[test]
fn test_merge() {
    assert_eq!(Range::merge(&[Range(0, 2), Range(3, 5)]), vec![Range(0, 5)]);
    assert_eq!(Range::merge(&[Range(0, 2), Range(1, 5)]), vec![Range(0, 5)]);
    assert_eq!(
        Range::merge(&[Range(0, 2), Range(4, 5)]),
        vec![Range(0, 2), Range(4, 5)]
    );
}

fn main() -> anyhow::Result<()> {
    let input = lines()?;
    let insts = input
        .iter()
        .map(|l| l.parse())
        .collect::<Result<Vec<Inst>, _>>()?;
    let mut candidates = vec![Range(2026, 2026)];
    for &i in insts.iter().rev() {
        let inv: Vec<_> = candidates.into_iter().flat_map(|y| i.inverse(y)).collect();
        candidates = Range::merge(&inv);
    }
    println!("{}", candidates.into_iter().map(Range::count).sum::<i64>());
    Ok(())
}
