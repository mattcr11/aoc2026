use std::{str::FromStr};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    match Forest::from_str(input) {
        Ok(forest) => Some(forest.boxes() as u64),
        Err(_) => None,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    match Forest::from_str(input) {
        Ok(forest) => Some(forest.boxes_with_rotation() as u64),
        Err(_) => None,
    }
}

#[derive(Clone)]
struct Forest {
    pub trees: Vec<Vec<usize>>,
}

impl FromStr for Forest {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        let tree_indexes = input
            .lines()
            .map(|line| line.match_indices("#").map(|(i, _)| i).collect::<Vec<_>>())
            .collect::<Vec<_>>();

        Ok(Forest {
            trees: tree_indexes,
        })
    }
}

impl Forest {
    fn boxes(&self) -> usize {
        let mut box_count = 0;

        for top_row in 0..self.trees.len() {
            for id_index in 0..self.trees[top_row].len().saturating_sub(1) {
                let left_column = self.trees[top_row][id_index];
                for right_column in self.trees[top_row][(id_index + 1)..].iter() {
                    let row_offset = (*right_column).saturating_sub(left_column);
                    let bottom_row = top_row + row_offset;
                    if bottom_row >= self.trees.len() {
                        continue;
                    }

                    if [left_column, *right_column]
                        .iter()
                        .all(|item| self.trees[bottom_row].contains(item))
                    {
                        box_count += 1;
                    }
                }
            }
        }
        box_count
    }

    fn boxes_with_rotation(&self) -> usize {
        let mut boxes = 0; //HashSet::new();
        for top_left_row in 0..(self.trees.len() - 1) {
            for top_left_column in self.trees[top_left_row][0..self.trees[top_left_row].len()]
                .iter()
                .cloned()
            {
                for top_right_row in top_left_row..(self.trees.len()) {
                    for top_right_column in self.trees[top_right_row]
                        .iter()
                        .cloned()
                        .filter(|column| *column > top_left_column)
                    {
                        let dx = top_right_column - top_left_column;
                        let dy = top_right_row - top_left_row;

                        let bottom_right_row = top_right_row + dx;
                        let bottom_right_column = match top_right_column.checked_sub(dy) {
                            Some(column) => column,
                            None => continue,
                        };

                        let bottom_left_row = match bottom_right_row.checked_sub(dy) {
                            Some(row) => row,
                            None => continue,
                        };
                        let bottom_left_column = match bottom_right_column.checked_sub(dx) {
                            Some(column) => column,
                            None => continue,
                        };

                        if let Some(bottom_right_row_reference) = self.trees.get(bottom_right_row) {
                            if bottom_right_row_reference.contains(&bottom_right_column) {
                                if let Some(bottom_left_row_reference) =
                                    self.trees.get(bottom_left_row)
                                {
                                    if bottom_left_row_reference.contains(&bottom_left_column) {
                                        boxes += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        boxes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        // let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        // assert_eq!(result, None);

        let input1 = r"#...#
.....
.....
.....
#...#";

        let result = part_one(input1);
        assert_eq!(result, Some(1));

        let input2 = r".#..#
.....
.....
.#..#
.....";

        let result2 = part_one(input2);
        assert_eq!(result2, Some(1));
    }

    #[test]
    fn test_part_two() {
        // existing test code...
        // let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        // assert_eq!(result, None);

        // Example with 5 squares
        let input_5 = r"#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part_two(input_5), Some(5));

        // Examples each containing 1 square
        let inputs_1 = [
            r"#...#
.....
.....
.....
#...#",
            r".#...
....#
.....
#....
...#.",
            r"..#..
.....
#...#
.....
..#..",
            r"....#..
.......
#......
.......
......#
.......
..#....",
        ];
        for input in &inputs_1 {
            assert_eq!(part_two(input), Some(1));
        }

        // Examples each containing 6 squares
        let inputs_6 = [
            r"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        ];
        for input in &inputs_6 {
            assert_eq!(part_two(input), Some(6));
        }

        // Example containing 196 squares
        let input_196 = r"#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part_two(input_196), Some(196));
    }
}
