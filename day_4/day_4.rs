use std::fs;

fn calculate_minimal_instructions(barcode : Vec<char>) -> usize {
    let mut response = 0;
    let mut instructions_filled = 0;
    let mut first_char = '?';
    for i in 0..barcode.len()-1 {
        if first_char == '?' && barcode[i] != '?' {
            first_char = barcode[i];
        }

        if barcode[i] != '?' {
            instructions_filled += 1
        }
    }

    if instructions_filled == 0 || instructions_filled == 1 { response = 1 }

    let patron: Vec<char> = Vec::new();
    patron.push(first_char);

    response
}

fn get_total_number_required_instructions(barcodes: Vec<Vec<char>>) -> usize {
    let mut total = 0;
    for barcode in barcodes  {
        total += calculate_minimal_instructions(barcode);
    }
    total
}

pub fn day_four_the_answer() {
    let file = fs::read_to_string("./day_4/input.txt").unwrap();
    let barcodes = file.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
    let response = get_total_number_required_instructions(barcodes);

    println!("[Day 4  - part one ] The answer is {}", response);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_four_the_answer_happy_path() {
        day_four_the_answer();
    }

    #[test]
    fn get_total_number_required_instructions_test() {
        let file = fs::read_to_string("./day_4/test_cases/whole_test.txt").unwrap();

        let barcodes = file.lines().map(|line| line.chars().collect::<Vec<char>>()).collect::<Vec<Vec<char>>>();
        let response =get_total_number_required_instructions(barcodes);

        assert!(response > 0);
        assert_eq!(response, 16);
    }

    #[test]
    fn calculate_minimal_instructions_test_1() {
        assert_eq!(
            calculate_minimal_instructions("???".chars().collect::<Vec<char>>()),
            1
        )
    }
    #[test]
    fn calculate_minimal_instructions_test_2() {
        assert_eq!(
            calculate_minimal_instructions("??b?????".chars().collect::<Vec<char>>()),
            1
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_3() {
        assert_eq!(
            calculate_minimal_instructions("?rv".chars().collect::<Vec<char>>()),
            2
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_4() {
        assert_eq!(
            calculate_minimal_instructions("rgbrgbrgbr".chars().collect::<Vec<char>>()),
            3
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_5() {
        assert_eq!(
            calculate_minimal_instructions("o??v???y".chars().collect::<Vec<char>>()),
            5
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_6() {
        assert_eq!(
            calculate_minimal_instructions("??bg?v??".chars().collect::<Vec<char>>()),
            4
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_7() {
        assert_eq!(
            calculate_minimal_instructions("r?v".chars().collect::<Vec<char>>()),
            3
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_8() {
        assert_eq!(
            calculate_minimal_instructions("r?r".chars().collect::<Vec<char>>()),
            2
        )
    }

    #[test]
    fn calculate_minimal_instructions_test_9() {
        assert_eq!(
            calculate_minimal_instructions("?rv".chars().collect::<Vec<char>>()),
            2
        )
    }
}