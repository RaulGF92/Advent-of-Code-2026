use std::collections::HashMap;
use std::fs;
pub fn get_frequencies(ids: &Vec<i16>) -> HashMap<i16, i16> {
    let mut frequencies = HashMap::new();
    ids.iter().for_each(|id| {
        frequencies
            .entry(*id)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    });
    frequencies
}

pub fn get_keys_sorted_by_frequency(frequencies: &HashMap<i16, i16>) -> Vec<i16> {
    let mut keys: Vec<_> = frequencies.keys().copied().collect();
    keys.sort_by(|a, b| {
        frequencies.get(b).cmp(&frequencies.get(a))
    });
    keys
}

pub fn searching_most_three_frequent_ids(ids: &Vec<i16>) -> HashMap<i16, i16> {
    let frequencies = get_frequencies(ids);
    let keys = get_keys_sorted_by_frequency(&frequencies);

    let mut response = HashMap::new();
    for key in keys.iter().take(3) {
        response.insert(*key, frequencies[key]);
    }

    response
}

pub fn searching_lest_three_frequent_ids(ids: &Vec<i16>) -> HashMap<i16, i16> {
    let frequencies = get_frequencies(ids);
    let mut keys = get_keys_sorted_by_frequency(&frequencies);
    keys.reverse();

    let mut response = HashMap::new();
    for key in keys.iter().take(3) {
        response.insert(*key, frequencies[key]);
    }

    response
}


pub fn day_one_the_answer_part_one(numbers: &Vec<i16>) -> i32 {
    let most_frequent = searching_most_three_frequent_ids(numbers);
    most_frequent.keys().fold(1, |acc, e| acc * i32::from(*e))
}

pub fn day_one_the_answer_part_two(numbers: &Vec<i16>) -> i32 {
    let less_frequent = searching_lest_three_frequent_ids(numbers);
    less_frequent.keys().fold(1, |acc, e| acc * i32::from(*e))
}

pub fn day_one_the_answer() {
    let numbers = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/day_1/ids.txt")).expect("TODO: panic message");
    let number_vec: Vec<_> = numbers.lines()
        .map(|x| x.parse::<i16>())
        .map(|x| x.unwrap())
        .collect();

    let day_1_ans = day_one_the_answer_part_one(&number_vec);
    let day_2_ans = day_one_the_answer_part_two(&number_vec);

    println!("[Day 1 - part one] The answer is {}", day_1_ans);
    println!("[Day 1 - part two] The answer is {}", day_2_ans);
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn test_add() {
        let data: Vec<i16> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78,
            43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
        ];
        let most_repeated = searching_most_three_frequent_ids(&data);
        let ans = most_repeated.keys()
            .fold(1, |acc, e| {
                acc *  i32::from(*e)
            });
        assert_eq!(ans, 186276);
    }

}