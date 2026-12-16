use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy)]
enum Op {
    Append(i32),
    Mul(i32),
    Div(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

impl Op {
    fn press(self, x: i32) -> i32 {
        match self {
            Op::Append(a) => x * 10 + a,
            Op::Mul(a) => x * a,
            Op::Div(a) => x / a,
            Op::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => {
                let x = format!("{x:o}");
                x.parse().unwrap()
            }
            Op::Bksp => x / 10,
        }
    }
}

fn main() -> anyhow::Result<()> {
    let buttons = [
        Op::Append(9),
        Op::Replace(0, 2),
        Op::Replace(1, 9),
        Op::Mul(7),
        Op::Bksp,
        Op::Div(2),
        Op::Mul(8),
        Op::Append(4),
        Op::Oct,
    ];
    let mut reachable = BTreeSet::from([0]);
    for _ in 0..3 {
        let mut next = reachable.clone();
        for &x in &reachable {
            for &b in &buttons {
                next.insert(b.press(x));
            }
        }
        reachable = next;
    }
    let ans = reachable.iter().sum::<i32>();
    println!("{ans}");
    Ok(())
}
