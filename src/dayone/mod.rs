use anyhow::{Ok, Result, anyhow};
use regex::Regex;

use crate::utils::LineReader;

pub struct Dial {
    pub start: i64,
    pub stop: i64,
    pub curr: i64,
    pub zero_hits: i64,
}

#[derive(Clone, Debug)]
pub enum ArrowMoveInstruction {
    Left(u64),  // lower
    Right(u64), // higher
}

impl Dial {
    pub fn new(start: i64, stop: i64, curr: i64) -> Self {
        Self {
            start,
            stop,
            curr,
            zero_hits: 0,
        }
    }

    pub fn next_position(&mut self, instruction: &ArrowMoveInstruction) -> i64 {
        let ins = instruction.clone();
        let len = self.stop - self.start + 1;
        match ins {
            ArrowMoveInstruction::Left(_steps) => {
                let mut steps = _steps;
                if (_steps as i64) > self.stop {
                    let rotations = _steps as i64 / len;
                    self.zero_hits += rotations;
                    steps = ((_steps as i64) % len) as u64
                }
                let mut n = self.curr - (steps as i64);
                if n < self.start {
                    n = self.stop + n + 1;
                    if n != 0 && self.curr != 0 {
                        println!(
                            "LEFT {}  NEW POS :: {} :: adding to {}",
                            steps, n, self.zero_hits
                        );
                        self.zero_hits += 1;
                    }
                    return n;
                };
                n
            }
            ArrowMoveInstruction::Right(_steps) => {
                let mut steps = _steps;
                if (_steps as i64) > self.stop {
                    let rotations = _steps as i64 / len;
                    self.zero_hits += rotations;
                    steps = ((_steps as i64) % len) as u64
                }
                let mut n = self.curr + (steps as i64);
                if n > self.stop {
                    n = n - self.stop - 1;
                    if n != 0 && self.curr != 0 {
                        println!(
                            "RIGHT {}  NEW POS :: {} :: adding to {}",
                            steps, n, self.zero_hits
                        );
                        self.zero_hits += 1;
                    }
                    return n;
                };
                n
            }
        }
    }

    pub fn execute(&mut self, instruction: &ArrowMoveInstruction) {
        let next = self.next_position(instruction);
        println!("Old Position is:: {}", self.curr);
        self.curr = next;
        println!("New Position is:: {}", next);
        if next == 0 {
            self.zero_hits += 1;
        }
    }

    pub fn instruction_parser(line: &str) -> Result<ArrowMoveInstruction> {
        let re = Regex::new(r"^([A-Za-z]+)(\d+)$")?;
        let captures = re.captures(line).unwrap();
        let prefix = &captures[1];
        let number = &captures[2];

        let parsed_movement = number.parse::<u64>()?;

        match prefix {
            "L" => Ok(ArrowMoveInstruction::Left(parsed_movement)),
            "R" => Ok(ArrowMoveInstruction::Right(parsed_movement)),
            _ => Err(anyhow!("Invalid value")),
        }
    }

    pub fn process(&mut self, reader: &mut LineReader) -> Result<()> {
        reader.process(|line| -> Result<()> {
            let instruction = Self::instruction_parser(line.as_str())?;
            self.execute(&instruction);
            Ok(())
        })
    }
}
