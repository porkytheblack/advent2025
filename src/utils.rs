use std::{
    fs::File,
    io::{BufRead, BufReader, Lines},
};

use anyhow::Result;

pub struct LineReader {
    pub lines: Lines<BufReader<File>>,
}

impl LineReader {
    pub fn new(file_path: &str) -> Result<Self> {
        let buffer = BufReader::new(File::open(file_path)?);
        let lines = buffer.lines();

        Ok(Self { lines })
    }

    pub fn process<F>(&mut self, mut line_processor: F) -> Result<()>
    where
        F: FnMut(String) -> Result<()>,
    {
        for line in &mut self.lines {
            match line {
                Ok(v) => match line_processor(v.clone()) {
                    Ok(_) => {
                        println!("processed :: {}", v);
                    }
                    Err(e) => {
                        println!("Failed to process :: {}", v);
                        println!("An error occured :: {e}");
                        break;
                    }
                },
                Err(e) => {
                    println!("Failed to read line :: {}", e);
                    break;
                }
            }
        }
        Ok(())
    }
}
