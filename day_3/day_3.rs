use std::fs;
fn file_to_matrix(input: &str) -> Vec<Vec<String>> {
    let contents = fs::read_to_string(input)
        .expect("Should have been able to read the file");

    contents.lines()
        .map(|s| {
            String::from(s).chars()
                .map(|s|String::from(s)).collect()
        })
        .collect()
}

struct SquarePointer {
    start_x: usize,
    start_y: usize,
    direction: char, // r, l ,d
    left_distance: usize,
    right_distance: usize,
    down_distance: usize,
}

fn handle_pointer(matrix: &Vec<Vec<String>>, pointer : SquarePointer) -> usize {
    let max_x = matrix.first().unwrap().len();
    let max_y = matrix.len();
    let mut pointers: Vec<SquarePointer> = Vec::new();
    let mut  count = 0;

    if pointer.direction == 'r' {
     for right in pointer.start_x..max_x  {
         if matrix[pointer.start_y][right] == "#" {
             pointers.push(SquarePointer {
                 start_x: right,
                 start_y: pointer.start_y,
                 direction: 'd',
                 right_distance: right - pointer.start_x,
                 left_distance: pointer.left_distance,
                 down_distance: pointer.down_distance,
             })
         }
     }
 } else if pointer.direction == 'd' {
        for down in pointer.start_y..max_y {
           if matrix[down][pointer.start_x] == "#" {
               let distance = pointer.start_y + down;
               if pointer.right_distance == distance {
                   pointers.push(SquarePointer {
                       start_x: pointer.start_x,
                       start_y: down,
                       direction: 'l',
                       right_distance: pointer.right_distance,
                       left_distance: pointer.left_distance,
                       down_distance: distance,
                   })
               }
           }
        }

 } else if pointer.direction == 'l' {
     for left in (0..pointer.start_x).rev() {
         if matrix[pointer.start_y][left] == "#" {
             let distance = pointer.start_x - left;
             if pointer.down_distance == distance {
                 count += 1
             }
         }
     }
 }
    for pointer in pointers {
        count += handle_pointer(&matrix, pointer);
    }
    count
}


pub fn find_all_squares(matrix: Vec<Vec<String>>) -> usize {
    let tree = "#";

    let max_y = matrix.len();
    let max_x = matrix[0].len();

    let mut count = 0;
    for y in 0..max_y {
        for x in 0..max_x {
            if matrix[y][x] == tree  {
               count += handle_pointer(&matrix, SquarePointer{
                   start_x : x,
                   start_y : y,
                   direction: 'r',
                   left_distance: 0,
                   right_distance: 0,
                   down_distance: 0,
               })
            }
        }
    }

    count
}
pub fn day_three_the_answer() {
    let matrix = file_to_matrix("./day_3/input.txt");
    let squares = find_all_squares(matrix);

    println!("[Day 3  - part one ] The answer is {}", squares);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_to_matrix_test() {
        let test_one = file_to_matrix("./day_3/test_cases/case1_1.txt");
        assert_eq!(test_one.len(), 5);
        assert_eq!(test_one[0].len(), 5);
        assert_eq!(test_one[0][1], ".".to_string());

        let test_two = file_to_matrix("./day_3/test_cases/case2_3.txt");
        assert_eq!(test_two.len(), 7);
        assert_eq!(test_two[0].len(), 7);
        assert_eq!(test_two[0][3], ".".to_string());
    }
    #[test]
    fn day_3_case_1_1() {
        let input = file_to_matrix("./day_3/test_cases/case1_1.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn day_3_case_1_2() {
        let input = file_to_matrix("./day_3/test_cases/case1_2.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn day_3_case_1_3() {
        let input = file_to_matrix("./day_3/test_cases/case1_3.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn day_3_case_1_4() {
        let input = file_to_matrix("./day_3/test_cases/case1_4.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 1);
    }

    #[test]
    fn day_3_case_2_1() {
        let input = file_to_matrix("./day_3/test_cases/case2_1.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 2);
    }

    #[test]
    fn day_3_case_2_2() {
        let input = file_to_matrix("./day_3/test_cases/case2_2.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 2);
    }

    #[test]
    fn day_3_case_2_3() {
        let input = file_to_matrix("./day_3/test_cases/case2_3.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 2);
    }

    #[test]
    fn day_3_case_2_4() {
        let input = file_to_matrix("./day_3/test_cases/case2_4.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 2);
    }

    #[test]
    fn day_3_case_5_1() {
        let input = file_to_matrix("./day_3/test_cases/case5_1.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 5);
    }

    #[test]
    fn day_3_case_30_1() {
        let input = file_to_matrix("./day_3/test_cases/case30_1.txt");
        let answer = find_all_squares(input);
        assert_eq!(answer, 30);
    }
}