use std::{
    fs::File,
    io::{BufRead, BufReader, stdin},
    time::Instant,
};

use bloom_filter::{BloomFilter, BloomFilterError, FALSE_POSITIVE_PROBABILITY};

mod bloom_filter;

const DATASET: &str = "users.txt";

fn main() {
    if let Err(e) = run() {
        match e {
            BloomFilterError::Io(err) => {
                eprintln!("Error reading dataset {DATASET}: {err}");
            }
            BloomFilterError::InvalidIndex => {
                eprintln!("Index out of bounds, aborting")
            }
        }
    }
}

fn run() -> Result<(), BloomFilterError> {
    let start = Instant::now();
    let file = File::open(DATASET)?;
    let lines = BufReader::new(&file).lines().count();

    let mut bf = BloomFilter::new(lines, FALSE_POSITIVE_PROBABILITY);

    let file = File::open(DATASET)?;
    let reader = BufReader::new(&file);

    for line in reader.lines() {
        let line = line?;
        bf.add(line.trim())?;
    }

    let duration = start.elapsed();
    println!("Initialised bloom filter with {lines} usernames in {duration:?}");

    loop {
        println!("\nEnter a username to check if it exists:");

        let mut query = String::new();
        stdin().read_line(&mut query)?;
        let query = query.trim();
        let exists = bf.check(query)?;

        if exists {
            println!("Result: might exist, check dataset? (y/n)");
            let mut input = String::new();
            stdin().read_line(&mut input)?;
            if input.trim().to_lowercase() == "y" {
                println!("Checking dataset...");
                let file = File::open(DATASET)?;
                let reader = BufReader::new(file);
                let mut found = false;

                for line in reader.lines() {
                    if line? == query {
                        found = true;
                        break;
                    }
                }

                if found {
                    println!("User exists");
                } else {
                    println!("User does not exist");
                }
            }
        } else {
            println!("Result: does not exist");
        }
    }
}
