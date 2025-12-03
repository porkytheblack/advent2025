use advent2025::{daythree::BatteryBank, utils::LineReader};
use anyhow::Result;

pub fn main() -> Result<()> {
    let mut reader = LineReader::new("./inputs/3.txt")?;

    BatteryBank::process(&mut reader)?;

    Ok(())
}
