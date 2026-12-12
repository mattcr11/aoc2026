advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let input = input.trim();
    let tree_indexes = input
        .lines()
        .map(|line| line.match_indices("#").map(|(i, _)| i).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    dbg!(&tree_indexes);

    let mut box_count = 0;

    for top_row in 0..tree_indexes.len() {
        for id_index in 0..tree_indexes[top_row].len().saturating_sub(1) {
            let left_column = tree_indexes[top_row][id_index];
            for right_column in tree_indexes[top_row][(id_index + 1)..].iter() {
                let row_offset = right_column - left_column;
                let bottom_row = top_row + row_offset;
                if bottom_row >= tree_indexes.len() {
                    continue;
                }
                dbg!(&left_column, &right_column, &top_row, &bottom_row);
                match [left_column, *right_column]
                    .iter()
                    .all(|item| tree_indexes[bottom_row].contains(item))
                {
                    true => {
                        box_count += 1;
                    }
                    false => {}
                }
            }
        }
    }
    Some(box_count)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

fn rotate_map(map: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let y_center = map.len() as f32 / 2.0;
    let x_center = map[0].len() as f32 / 2.0;

    todo!()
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
