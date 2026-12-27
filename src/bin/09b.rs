use adventofcode2026::lines;
use itertools::Itertools;

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }
    fn find(&mut self, x: usize) -> usize {
        let p = self.parent[x];
        if p == x {
            return x;
        }
        let root = self.find(p);
        self.parent[x] = root;
        root
    }
    fn same(&mut self, x: usize, y: usize) -> bool {
        self.find(x) == self.find(y)
    }
    fn unite(&mut self, x: usize, y: usize) {
        let x = self.find(x);
        let y = self.find(y);
        if x == y {
            return;
        }
        if self.size[x] > self.size[y] {
            self.parent[y] = x;
            self.size[x] += self.size[y];
        } else {
            self.parent[x] = y;
            self.size[y] += self.size[x];
        }
    }
    fn get_size(&mut self, x: usize) -> usize {
        let root = self.find(x);
        self.size[root]
    }
}

const DIRS: [(usize, usize); 4] = [(0, 1), (1, 0), (0, !0), (!0, 0)];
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
    let id = |i: usize, j: usize| i * width + j;
    let mut uf = UnionFind::new(height * width);
    let connect = |field: &Vec<Vec<u8>>, uf: &mut UnionFind, i: usize, j: usize| {
        if field[i][j] == b'.' || field[i][j] == b'#' {
            return;
        }
        for (&o, &(di, dj)) in open(field[i][j]).iter().zip(&DIRS) {
            if !o {
                continue;
            }
            let ni = i.wrapping_add(di);
            let nj = j.wrapping_add(dj);
            uf.unite(id(i, j), id(ni, nj));
        }
    };
    let mut final_size = 0;
    for i in 0..height {
        for j in 0..width {
            if field[i][j] != b'#' {
                final_size += 1;
            }
            connect(&field, &mut uf, i, j);
        }
    }
    loop {
        let mut changed = false;
        for i in 0..height {
            for j in 0..width {
                if field[i][j] != b'.' {
                    continue;
                }
                let v = DIRS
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
                            && open(w).iter().zip(&DIRS).all(|(&o, &(di, dj))| {
                                let ni = i.wrapping_add(di);
                                let nj = j.wrapping_add(dj);
                                if !o || ni >= height || nj >= width || field[ni][nj] != b'.' {
                                    return true;
                                }
                                uf.get_size(id(i, j)) == final_size
                                    || !uf.same(id(i, j), id(ni, nj))
                            })
                    })
                    .collect_array()
                {
                    field[i][j] = wire;
                    connect(&field, &mut uf, i, j);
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
        println!("{row}");
    }
    println!("{ans}");

    Ok(())
}
