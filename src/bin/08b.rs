use adventofcode2026::lines;

fn section_of(dist: usize) -> (usize, usize) {
    let mut l = 0;
    let mut r = 1_000_000_000;
    while l + 1 < r {
        let m = (l + r) / 2;
        let begin = m * (m + 1) / 2;
        if begin > dist {
            r = m;
        } else {
            l = m;
        }
    }
    let section = l;
    let index_in_section = dist - section * (section + 1) / 2;
    (section, index_in_section)
}

#[test]
fn test_section_of() {
    assert_eq!(section_of(0), (0, 0));
    assert_eq!(section_of(1), (1, 0));
    assert_eq!(section_of(2), (1, 1));
    assert_eq!(section_of(3), (2, 0));
}

fn char_at(seed: &[u8], pos: usize) -> u8 {
    if let Some(&c) = seed.get(pos) {
        return c;
    }
    let (section, index_in_section) = section_of(pos - seed.len());
    // i-th section: copied from [i..2*i+1]
    let origin = 2 * section - index_in_section;
    char_at(seed, origin)
}

fn main() -> anyhow::Result<()> {
    let mut input = lines()?
        .into_iter()
        .map(|s| s.split_once(": ").unwrap().1.to_owned());
    let word = input.next().unwrap().into_bytes();
    let start: usize = input.next().unwrap().parse()?;
    let start = start - 1 + 100000000000000;
    let length: usize = input.next().unwrap().parse()?;
    let mut password = String::new();
    for i in 0..length {
        password.push(char_at(&word, start + i) as char);
    }
    println!("{password}");
    Ok(())
}
