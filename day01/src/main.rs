use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};
use anyhow::Result;
use log::{debug, info};

fn common_ids(k: usize, ids: &[String]) -> Result<Vec<usize>> {
    let mut frequency_map: HashMap<&String, usize> = HashMap::new();
    for id in ids {
        *frequency_map.entry(id).or_default() += 1;
    }

    let mut counts: Vec<_> = frequency_map.into_iter().collect();
    counts.sort_by_key(|&(id, count)| (Reverse(count), id));

    counts.into_iter().take(k).map(|(id, _)| id.parse::<usize>().map_err(Into::into)).collect()
}

fn main() -> Result<()> {
    let input = aoc_util::init()?;

    let common_ids = common_ids(3, &input)?;

    let mult = common_ids.iter().product::<usize>();

    info!("{mult}");

    Ok(())
}
