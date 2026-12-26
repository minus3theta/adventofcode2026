use adventofcode2026::lines;
use itertools::Itertools;

const WIRES: [u8; 6] = [b'F', b'7', b'J', b'L', b'-', b'|'];

fn open(c: u8) -> [bool; 4] {
    match c {
        b'#' => [false, false, false, false],
        b'F' => [true, true, false, false],
        b'7' => [false, true, true, false],
        b'J' => [false, false, true, true],
        b'L' => [true, false, false, true],
        b'-' => [true, false, true, false],
        b'|' => [false, true, false, true],
        _ => unreachable!(),
    }
}

fn base_cost(c: u8) -> usize {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn main() -> anyhow::Result<()> {
    let mut field = lines()?
        .into_iter()
        .map(String::into_bytes)
        .collect::<Vec<_>>();
    let height = field.len();
    let width = field[0].len();
    loop {
        let mut changed = false;
        for i in 0..height {
            for j in 0..width {
                if field[i][j] != b'.' {
                    continue;
                }
                let v = [(0, 1), (1, 0), (0, !0), (!0, 0)]
                    .iter()
                    .enumerate()
                    .map(|(dir, &(di, dj))| {
                        let ni = i.wrapping_add(di);
                        let nj = j.wrapping_add(dj);
                        match field.get(ni).and_then(|nr| nr.get(nj)) {
                            None => Some(false),
                            Some(&b'.') => None,
                            Some(&nc) => Some(open(nc)[(dir + 2) % 4]),
                        }
                    })
                    .collect_array::<4>()
                    .unwrap();
                if let Some([&wire]) = WIRES
                    .iter()
                    .filter(|&&w| {
                        open(w)
                            .iter()
                            .zip(&v)
                            .all(|(&s, &t)| t.map_or(true, |t| t == s))
                    })
                    .collect_array()
                {
                    field[i][j] = wire;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut ans = 0;
    for (i, row) in field.iter().enumerate() {
        ans += row
            .iter()
            .enumerate()
            .map(|(j, &wire)| base_cost(wire) * (i + j * 1000 + 1))
            .sum::<usize>();
        let row = str::from_utf8(row).unwrap();
        eprintln!("{row}");
    }
    println!("{ans}");

    Ok(())
}
