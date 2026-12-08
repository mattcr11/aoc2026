use std::collections::HashSet;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let input = input.trim();
    let result = [0]
        .into_iter()
        .chain(input.chars().map(|c| char_to_num(&c)))
        .zip(input.chars().map(|c| char_to_num(&c)))
        .map(|(first, second)| match (second - first).rem_euclid(6) {
            0 => 6,
            x => x,
        })
        .fold(0, |acc, el| acc + el);

    Some(result as u64)
}

fn char_to_num(character: &char) -> i64 {
    match character {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim();
    let unique_characters_set = input.chars().collect::<HashSet<char>>();
    let unique_characters = unique_characters_set.iter().collect::<Vec<_>>();

    let mut characters_other_than_r = unique_characters
        .iter()
        .cloned()
        .filter(|element| **element != 'r')
        .map(|c| char_to_num(c))
        .collect::<Vec<_>>();
    characters_other_than_r.sort();
    let transitions = characters_other_than_r.len();

    let transition_lengths = [0 as i64]
        .iter()
        .chain(characters_other_than_r.iter().rev())
        .zip(characters_other_than_r.iter().rev())
        .map(|(a, b)| (b - a).rem_euclid(6))
        .collect::<Vec<_>>();

    let full_length_total = (input.len() - transitions) * 6;

    let transition_total = transition_lengths.iter().sum::<i64>() as u64;

    Some(full_length_total as u64 + transition_total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        //let result = part_one(&advent_of_code::template::read_file("examples", DAY));

        let distance = part_one("obbvb");
        assert_eq!(distance, Some(16));

        let distance = part_one("roygbv");
        assert_eq!(distance, Some(11));

        let distance = part_one("vbgyor");
        assert_eq!(distance, Some(30));

        let distance = part_one("vvvvvv");
        assert_eq!(distance, Some(35));
    }

    #[test]
    fn test_part_two() {
        //let result = part_two(&advent_of_code::template::read_file("examples", DAY));

        let distance = part_two("rybryb");
        assert_eq!(distance, Some(32));

        let distance = part_two("vrvbvg");
        assert_eq!(distance, Some(33));

        let distance = part_two("groovyyoyo");
        assert_eq!(distance, Some(32));

        let distance = part_two("roygbvroygbvroygbv");
        assert_eq!(distance, Some(103));
    }
}
