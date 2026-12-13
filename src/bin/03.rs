use std::{ops::Rem, str::FromStr};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    match Forest::from_str(input) {
        Ok(forest) => {
            Some(forest.boxes() as u64)
        },
        Err(_) => None,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

struct Forest {
    trees: Vec<Vec<usize>>,
    width: usize,
}

impl FromStr for Forest {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        let tree_indexes = input
            .lines()
            .map(|line| line.match_indices("#").map(|(i, _)| i).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let width = tree_indexes.len();

        Ok(Forest {
            trees: tree_indexes,
            width,
        })
    }
}

impl Forest {
    fn rotate_coordinate(&self, squares: i32, row: usize, column: usize) -> (usize, usize) {
        let column_center = self.width as f32 / 2.0;
        let row_center = self.trees.len() as f32 / 2.0;

        let column_ring = (column_center - (column_center - column as f32).abs()).round() as usize;
        let row_ring = (row_center - (row_center - row as f32).abs()).round() as usize;

        let ring = column_ring.min(row_ring);

        let ring_width = self.width - ring;
        let ring_height = self.trees.len() - ring;
        let ring_length = (ring_width + ring_height) * 2 - 4;

        let ring_element_index = if row >= column {
            row + column - 2 * ring
        } else {
            ring_length / 2 + (self.width - column) + (self.trees.len() - row) - 2 * ring
        };

        let rotated_ring_element_index =
            (ring_element_index as i32 + squares).rem_euclid(ring_length as i32) as usize;

        let (rotated_row, rotated_column) = if rotated_ring_element_index <= ring_length / 2 {
            (
                ring + rotated_ring_element_index.saturating_sub(ring_width),
                ring + rotated_ring_element_index.min(ring_width),
            )
        } else {
            (
                ring + ring_height
                    - rotated_ring_element_index.saturating_sub(ring_length / 2 + ring_width),
                ring + ring_width
                    - rotated_ring_element_index
                        .saturating_sub(ring_length / 2)
                        .min(ring_width),
            )
        };

        (rotated_row, rotated_column)
    }

    fn boxes(&self) -> usize {
        let mut box_count = 0;

        for top_row in 0..self.trees.len() {
            for id_index in 0..self.trees[top_row].len().saturating_sub(1) {
                let left_column = self.trees[top_row][id_index];
                for right_column in self.trees[top_row][(id_index + 1)..].iter() {
                    let row_offset = right_column - left_column;
                    let bottom_row = top_row + row_offset;
                    if bottom_row >= self.trees.len() {
                        continue;
                    }

                    match [left_column, *right_column]
                        .iter()
                        .all(|item| self.trees[bottom_row].contains(item))
                    {
                        true => {
                            box_count += 1;
                        }
                        false => {}
                    }
                }
            }
        }
        box_count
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
