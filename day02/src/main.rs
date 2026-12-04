use anyhow::{Result, anyhow};
use log::info;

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

fn total_distance(instructions: &str) -> Result<usize> {
    let mut dist = 0;

    let mut pos = SEQ.chars().next().unwrap();
    for next in instructions.chars() {
        dist += distance(pos, next)?;
        pos = next;
    }

    Ok(dist)
}

fn main() -> Result<()> {
    let input = aoc_util::init()?;
    let input = input.first().ok_or_else(|| anyhow!("Empty input"))?;

    let distance = total_distance(input)?;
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
    fn examples(#[case] instructions: &str, #[case] expected: usize) -> Result<()> {
        assert_eq!(expected, total_distance(instructions)?);
        Ok(())
    }
}
