use crate::utils::LineReader;
use anyhow::Result;

pub struct NumberRange {
    pub start: i64,
    pub end: i64,
}

impl NumberRange {
    pub fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }

    pub fn is_valid_sequence(n: &str) -> bool {
        // sequence length * number of repetitions = length of string
        let num_len = n.len();
        let split_value = n
            .chars()
            .collect::<Vec<char>>()
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<String>>();
        println!("Split value:: {:?}", split_value.clone());

        let mut repeated_sequence = "".to_string();
        println!("Num:: {}", n.clone());
        for i in 0..num_len {
            let combined = [repeated_sequence.as_str(), split_value[i].as_str()].join("");
            println!("combined :: {}", combined.clone());

            let after_replaced = n.clone().replace(combined.as_str(), "");
            repeated_sequence = combined;

            if after_replaced.is_empty() {
                break;
            }
        }

        let after_replaced = n.replace(repeated_sequence.as_str(), "");

        println!("Repeated sequence :: {}", repeated_sequence.clone());

        after_replaced.is_empty() && repeated_sequence.len() != num_len
    }

    pub fn process_range(&self) -> Option<i64> {
        let mut invalids: Vec<i64> = vec![];

        for n in self.start..=self.end {
            let as_str = n.to_string();
            let trimmed = as_str.trim();
            if Self::is_valid_sequence(trimmed) {
                println!("Matched :: {}", n);
                invalids.push(n);
            }
        }
        if invalids.is_empty() {
            return None;
        };
        let total = invalids.iter().sum::<i64>();
        Some(total)
    }

    pub fn process(reader: &mut LineReader) -> Result<()> {
        let mut invalid_sum: i64 = 0;
        reader.process(|line| -> Result<()> {
            let ranges = line
                .split(",")
                .map(|range| -> i64 {
                    let range_parts = range.split("-").collect::<Vec<&str>>();
                    let start_str = range_parts[0];
                    let end_str = range_parts[1];

                    let start = start_str.parse::<i64>().unwrap_or(0);
                    let end = end_str.parse::<i64>().unwrap_or(0);

                    let range = Self::new(start, end);

                    let invalid = range.process_range();

                    if let Some(inv) = invalid {
                        println!("Invalid found :: {}", inv);
                        invalid_sum += inv;
                        return inv;
                    };

                    0
                })
                .collect::<Vec<i64>>();

            let total = ranges.iter().sum::<i64>();

            println!("Invalid Sum:: {}", total);
            println!("Other sum:: {}", invalid_sum);
            Ok(())
        })
    }
}
