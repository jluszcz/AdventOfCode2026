use anyhow::{Result, anyhow};
use log::info;
use std::collections::HashMap;

const SEQ: &str = "roygbv";
const SEQ_LEN: usize = SEQ.len();

fn distance(from: char, to: char) -> Result<usize> {
    let from = SEQ
        .find(from)
        .ok_or_else(|| anyhow!("Could not find '{from}'"))?;
    let to = SEQ
        .find(to)
        .ok_or_else(|| anyhow!("Could not find '{to}'"))?;

    Ok(if from == to {
        SEQ_LEN
    } else {
        (SEQ_LEN + to - from) % SEQ_LEN
    })
}

fn _ordered_distance(instructions: &str) -> Result<usize> {
    let mut dist = 0;

    let mut pos = SEQ.chars().next().unwrap();
    for next in instructions.chars() {
        dist += distance(pos, next)?;
        pos = next;
    }

    Ok(dist)
}

fn max_distance(instructions: &str) -> Result<usize> {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in instructions.chars() {
        if !SEQ.contains(c) {
            return Err(anyhow!("Could not find '{c}'"));
        }
        *counts.entry(c).or_default() += 1;
    }

    let mut dist = 0;

    let mut pos = SEQ.chars().next().unwrap();

    let order = SEQ[..1].chars().chain(SEQ[1..].chars().rev());
    for next in order {
        if let Some(count) = counts.get(&next) {
            dist += distance(pos, next)?;
            dist += SEQ_LEN * (count - 1);
            pos = next;
        }
    }

    Ok(dist)
}

fn main() -> Result<()> {
    let input = aoc_util::init()?;
    let input = input.first().ok_or_else(|| anyhow!("Empty input"))?;

    let distance = max_distance(input)?;
    info!("{distance}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case('v', 'b', 5)]
    #[case('v', 'v', 6)]
    fn test_distance(#[case] from: char, #[case] to: char, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, distance(from, to)?);
        Ok(())
    }

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_ordered_distance(#[case] instructions: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, _ordered_distance(instructions)?);
        Ok(())
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    #[case("rybryb", 32)]
    fn test_max_distance(#[case] instructions: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, max_distance(instructions)?);
        Ok(())
    }

    #[test]
    fn test_max_distance_rejects_unknown_color() {
        assert!(max_distance("roxgbv").is_err());
    }
}
