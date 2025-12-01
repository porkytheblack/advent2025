use advent2025::{dayone::Dial, utils::LineReader};
use anyhow::Result;

pub fn main() -> Result<()> {
    let mut dial = Dial::new(0, 99, 50);
    let mut reader = LineReader::new("inputs/1.txt")?;

    dial.process(&mut reader)?;

    println!("Password is:: {}", dial.zero_hits);

    Ok(())
}
