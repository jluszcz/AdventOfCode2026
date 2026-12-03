use anyhow::Result;
use aoc_util::math::ids_by_frequency;
use log::info;
use std::cmp::Reverse;

fn least_common_ids(k: usize, ids: &[String]) -> Result<Vec<usize>> {
    let mut counts = ids_by_frequency(ids);
    counts.sort_by_key(|&(id, count)| (count, id));

    counts
        .into_iter()
        .take(k)
        .map(|(id, _)| id.parse::<usize>().map_err(Into::into))
        .collect()
}

fn _most_common_ids(k: usize, ids: &[String]) -> Result<Vec<usize>> {
    let mut counts = ids_by_frequency(ids);
    counts.sort_by_key(|&(id, count)| (Reverse(count), id));

    counts
        .into_iter()
        .take(k)
        .map(|(id, _)| id.parse::<usize>().map_err(Into::into))
        .collect()
}

fn main() -> Result<()> {
    let input = aoc_util::init()?;

    let common_ids = least_common_ids(3, &input)?;

    let mult = common_ids.iter().product::<usize>();

    info!("{mult}");

    Ok(())
}
