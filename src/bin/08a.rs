use adventofcode2026::lines;

fn main() -> anyhow::Result<()> {
    let mut input = lines()?
        .into_iter()
        .map(|s| s.split_once(": ").unwrap().1.to_owned());
    let mut word = input.next().unwrap().into_bytes();
    let start: usize = input.next().unwrap().parse()?;
    let start = start - 1;
    let length: usize = input.next().unwrap().parse()?;
    let end = start + length;
    for i in 0.. {
        if word.len() >= end {
            break;
        }
        let copied = word[i..2 * i + 1].to_owned();
        word.extend(copied.into_iter().rev());
    }
    println!("{}", str::from_utf8(&word[start..end])?);
    Ok(())
}
