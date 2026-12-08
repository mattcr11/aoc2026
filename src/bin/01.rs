use std::collections::HashMap;

use nom::{
    IResult, Parser,
    character::complete::{digit1, line_ending},
    combinator::map,
    multi::many1,
    sequence::terminated,
};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let id_counts = match parse_list_map(input) {
        Ok((_, result)) => result,
        Err(_) => return None,
    };

    let mut sorted_ids = id_counts.into_iter().collect::<Vec<_>>();
    sorted_ids.sort_by_key(|(_, v)| *v);

    let id_multiplication = sorted_ids[sorted_ids.len() - 3..sorted_ids.len()]
        .iter()
        .take(3)
        .fold(1, |acc, (el, _)| acc * el);
    Some(id_multiplication as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let id_counts = match parse_list_map(input) {
        Ok((_, result)) => result,
        Err(_) => return None,
    };

    let mut sorted_ids = id_counts.into_iter().collect::<Vec<_>>();
    sorted_ids.sort_by_key(|(_, v)| *v);

    let id_multiplication = sorted_ids[0..3]
        .iter()
        .take(3)
        .fold(1, |acc, (el, _)| acc * el);
    Some(id_multiplication as u64)
}

fn parse_list_map(input: &str) -> IResult<&str, HashMap<u32, usize>> {
    let mut id_map = HashMap::new();
    let (remaining, _) = many1(terminated(
        map(digit1, |s: &str| match s.parse::<u32>() {
            Ok(id) => {
                id_map
                    .entry(id)
                    .and_modify(|entry| *entry += 1)
                    .or_insert(1 as usize);
            }
            Err(_) => {}
        }),
        line_ending,
    ))
    .parse(input)?;

    return Ok((remaining, id_map));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
