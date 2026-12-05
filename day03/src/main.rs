use anyhow::{Result, bail};
use aoc_util::grid::{Grid, print_grid};
use aoc_util::math::two_dimensional::Point;
use log::{debug, info};

fn parse_map(lines: &[String]) -> Result<Grid<bool>> {
    let rows = lines
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    _ => bail!("Unexpected map character '{c}'"),
                })
                .collect::<Result<Vec<_>>>()
        })
        .collect::<Result<Vec<_>>>()?;

    Grid::try_from(rows)
}

fn format_map(map: &Grid<bool>) -> Result<String> {
    let mut buffer = Vec::new();
    print_grid(map, |&tree| if tree { '#' } else { '.' }, &mut buffer)?;
    Ok(String::from_utf8(buffer)?)
}

fn count_squares(map: &Grid<bool>) -> Result<usize> {
    debug!("\n{}", format_map(map)?);

    let width = map.width();
    let height = map.height();

    let is_tree = |x, y| map.get(Point::new(x, y)) == Some(&true);

    let mut count = 0;

    for x in 0..width {
        for y in 0..height {
            if !is_tree(x, y) {
                continue;
            }

            // Past this column the square's bottom edge would fall below the grid.
            let max_right = width.min(x + height - y);

            for right in (x + 1)..max_right {
                if !is_tree(right, y) {
                    continue;
                }

                let size = right - x;
                let bottom = y + size;

                if is_tree(x, bottom) && is_tree(right, bottom) {
                    debug!(
                        "Found square: ({x}, {y}), ({right}, {y}), ({x}, {bottom}), ({right}, {bottom})"
                    );
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

fn count_rotated_squares(_map: &Grid<bool>) -> Result<usize> {
    todo!()
}

fn main() -> Result<()> {
    let input = aoc_util::init()?;
    debug!("Read {} lines", input.len());

    let map = parse_map(&input)?;

    let squares = count_squares(&map)?;
    info!("{squares}");

    let rotated_squares = count_rotated_squares(&map)?;
    info!("{rotated_squares}");

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use rstest::rstest;

    fn to_lines(map: &str) -> Vec<String> {
        map.lines().map(String::from).collect()
    }

    #[test]
    fn test_parse_map() -> Result<()> {
        let map = parse_map(&to_lines("#.\n.#"))?;
        assert_eq!(2, map.height());
        assert_eq!(2, map.width());
        assert_eq!(vec![vec![true, false], vec![false, true]], *map);
        Ok(())
    }

    #[test]
    fn test_parse_map_rejects_unknown_character() {
        assert!(parse_map(&to_lines("#.\n.x")).is_err());
    }

    #[test]
    fn test_parse_map_rejects_ragged_rows() {
        assert!(parse_map(&to_lines("#.\n.")).is_err());
    }

    #[test]
    fn test_format_map_round_trips() -> Result<()> {
        let map = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";
        assert_eq!(map, format_map(&parse_map(&to_lines(map))?)?);
        Ok(())
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_count_squares(#[case] map: &str, #[case] expected: usize) -> Result<()> {
        aoc_util::logging::init_test_logger()?;

        assert_eq!(expected, count_squares(&parse_map(&to_lines(map))?)?);
        Ok(())
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6)]
    #[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_count_rotated_squares(#[case] map: &str, #[case] expected: usize) -> Result<()> {
        aoc_util::logging::init_test_logger()?;

        assert_eq!(
            expected,
            count_rotated_squares(&parse_map(&to_lines(map))?)?
        );
        Ok(())
    }
}
