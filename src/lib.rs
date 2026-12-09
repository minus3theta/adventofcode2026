use std::io::{self, Read};

pub fn lines() -> anyhow::Result<Vec<String>> {
    let mut s = String::new();
    let mut stdin = io::stdin().lock();
    stdin.read_to_string(&mut s)?;
    Ok(s.lines().map(|l| l.to_owned()).collect())
}
