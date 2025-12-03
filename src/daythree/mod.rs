use anyhow::Result;

use crate::utils::LineReader;

pub struct BatteryBank {
    pub joltages: Vec<u64>,
}

impl BatteryBank {
    pub fn from_line(line: &str) -> Result<Self> {
        let js = line.chars().map(|c| c.to_string()).collect::<Vec<String>>();
        let js_ns = js
            .iter()
            .map(|j| j.parse::<u64>().unwrap_or(0))
            .collect::<Vec<u64>>();
        Ok(Self { joltages: js_ns })
    }

    fn choose_indices(n: usize, k: usize, digits: Vec<u64>) -> u64 {
        let mut res = Vec::new();
        let mut curr: Vec<usize> = (0..k).collect();

        let mut max = 0;

        loop {
            res.push(curr.clone());

            let combo = curr
                .iter()
                .map(|ind| digits[*ind])
                .fold("".to_string(), |acc, c| {
                    [acc.as_str(), c.to_string().as_str()].join("")
                });
            let combo_num = combo.parse::<u64>().unwrap_or(0);

            if combo_num > max {
                println!("Combo :: {}", combo_num);
                max = combo_num;
            } else {
                println!("Lower :: {}", combo_num);
            }

            // generate next combination in lexicographic order
            let mut i = k;
            while i > 0 {
                i -= 1;
                if curr[i] != i + n - k {
                    curr[i] += 1;
                    for j in i + 1..k {
                        curr[j] = curr[j - 1] + 1;
                    }
                    break;
                }
            }
            if i == 0 && curr[0] == n - k {
                println!("break");
                break;
            }
        }

        max
    }

    pub fn get_max_output(&self) -> u64 {
        let max = Self::choose_indices(self.joltages.len(), 12, self.joltages.clone());

        max
    }

    pub fn process(reader: &mut LineReader) -> Result<()> {
        let mut max_joltages: Vec<u64> = vec![];

        reader.process(|bank_line| -> Result<()> {
            let bank = Self::from_line(&bank_line)?;
            let max_out = bank.get_max_output();
            println!("LINE: {} MAX OUTPUT: {}", bank_line, max_out);
            max_joltages.push(max_out);
            Ok(())
        })?;

        let total_joltage = max_joltages.iter().sum::<u64>();

        println!("Total Joltage:: {:?}", total_joltage);

        Ok(())
    }
}
