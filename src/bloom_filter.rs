use bitvec::prelude::*;
use murmurhash3::murmurhash3_x86_32;
use rand::Rng;
use std::{f32::consts::LN_2, io};
use thiserror::Error;

pub const FALSE_POSITIVE_PROBABILITY: f32 = 0.01;

pub struct BloomFilter {
    bitvec: BitVec<u8>,
    seeds: Vec<u32>,
    m: usize,
}

#[derive(Error, Debug)]
pub enum BloomFilterError {
    #[error("Invalid index")]
    InvalidIndex,
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
}

impl BloomFilter {
    pub fn new(size: usize, false_positive_probability: f32) -> Self {
        let n = size;
        let m = Self::get_bit_array_size(n, false_positive_probability);
        let k = Self::get_hash_function_count(m, n);

        let bitvec = bitvec![u8, Lsb0; 0; m];
        let mut rng = rand::rng();
        let seeds: Vec<u32> = (0..k).map(|_| rng.random()).collect();

        Self { bitvec, seeds, m }
    }

    pub fn add(&mut self, item: &str) -> Result<(), BloomFilterError> {
        for seed in &self.seeds {
            let index = self.get_index(item, *seed);
            let mut bit = self
                .bitvec
                .get_mut(index)
                .ok_or(BloomFilterError::InvalidIndex)?;
            *bit = true;
        }

        Ok(())
    }

    pub fn check(&self, item: &str) -> Result<bool, BloomFilterError> {
        for seed in &self.seeds {
            let index = self.get_index(item, *seed);
            let bit = self
                .bitvec
                .get(index)
                .ok_or(BloomFilterError::InvalidIndex)?;

            if !*bit {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn get_index(&self, item: &str, seed: u32) -> usize {
        let hash = murmurhash3_x86_32(item.as_bytes(), seed) as usize;

        hash % self.m
    }

    fn get_bit_array_size(element_count: usize, false_positive_probability: f32) -> usize {
        let n = element_count as f32;
        let p = false_positive_probability;

        (-n * p.ln() / LN_2.powi(2)).ceil() as usize
    }

    fn get_hash_function_count(bit_array_size: usize, element_count: usize) -> u32 {
        let m = bit_array_size as f32;
        let n = element_count as f32;

        (m / n * LN_2).round() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::{BloomFilter, BloomFilterError};

    #[test]
    fn test_insert_and_check_existing() -> Result<(), BloomFilterError> {
        let mut bf = BloomFilter::new(3, 0.01);
        let alice = "alice";
        let bob = "bob";
        let charlie = "charlie";

        bf.add(alice)?;
        bf.add(bob)?;
        bf.add(charlie)?;
        assert_eq!(bf.check(alice).unwrap(), true);
        assert_eq!(bf.check(bob).unwrap(), true);
        assert_eq!(bf.check(charlie).unwrap(), true);

        Ok(())
    }

    #[test]
    fn test_insert_and_check_non_existing() -> Result<(), BloomFilterError> {
        let mut bf = BloomFilter::new(3, 0.01);
        let alice = "alice";
        let bob = "bob";
        let charlie = "charlie";

        bf.add(alice)?;
        bf.add(bob)?;
        bf.add(charlie)?;

        assert_eq!(bf.check("david").unwrap(), false);
        assert_eq!(bf.check("eve").unwrap(), false);
        assert_eq!(bf.check("frank").unwrap(), false);

        Ok(())
    }

    #[test]
    fn test_calculate_bit_array_size() {
        let element_count = 20;
        let false_positive_probability = 0.05;
        let size = BloomFilter::get_bit_array_size(element_count, false_positive_probability);
        assert_eq!(size, 125);
    }

    #[test]
    fn test_calculate_hash_function_count() {
        let element_count = 20;
        let false_positive_probability = 0.05;
        let size = BloomFilter::get_bit_array_size(element_count, false_positive_probability);
        let count = BloomFilter::get_hash_function_count(size, element_count);
        assert_eq!(count, 4);
    }
}
