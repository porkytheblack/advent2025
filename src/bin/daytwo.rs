use advent2025::{daytwo::NumberRange, utils::LineReader};
use anyhow::Result;
pub fn main() -> Result<()> {
    let mut reader = LineReader::new("./inputs/2.txt")?;
    NumberRange::process(&mut reader)?;
    Ok(())
}
