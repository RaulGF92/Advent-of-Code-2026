enum FieldPosition {
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6
}

struct RobotFarmPosition {
    window : i32,
    cursor : i8
}

impl RobotFarmPosition {

    pub fn new() -> RobotFarmPosition {
        Self {
            window: 0,
            cursor: 0,
        }
    }

    pub fn get_position_type(letter: &char) -> Result<FieldPosition, String> {
        match letter.to_ascii_uppercase() {
            'R' => Ok(FieldPosition::R),
            'O' => Ok(FieldPosition::O),
            'Y' => Ok(FieldPosition::Y),
            'G' => Ok(FieldPosition::G),
            'B' => Ok(FieldPosition::B),
            'V' => Ok(FieldPosition::V),
            _ => Err("Position not found".parse().unwrap())
        }
    }
    pub fn change_position(&mut self, field_position: FieldPosition) {
        let field_position_cursor = field_position as i8;
        if self.cursor >= field_position_cursor {
            self.window += 1;
        }
        self.cursor = field_position_cursor;
    }

    pub fn get_distance(self) -> i32 {
        (self.window * 6) + i32::from(self.cursor) - 1
    }
}

fn apply_robot_program(program: &Vec<char>) -> RobotFarmPosition {
   let mut robot_farm_position = RobotFarmPosition::new();

    for letter in program {
        let position = RobotFarmPosition::get_position_type(letter).unwrap();
        robot_farm_position.change_position(position);
    }

    robot_farm_position
}


fn optimized_route(program: &Vec<char>) -> Vec<char> {
    let start_value_letter = FieldPosition::R as i8;

    let mut  response = program.clone();
    response.sort_by(|a, b| {
        let type_a = RobotFarmPosition::get_position_type(a).unwrap() as i8;
        let type_b = RobotFarmPosition::get_position_type(b).unwrap() as i8;

        let value_a = if type_a == start_value_letter { 7i8 } else { type_a as i8  };
        let value_b = if type_b == start_value_letter { 7i8 } else { type_b as i8  };

        value_b.cmp(&value_a)
    });
    response
}

pub(crate) fn day_two_the_answer() {
    let program = include_str!("./input.txt").chars().collect::<Vec<char>>();
    let robot_farm_position = apply_robot_program(&program);

    println!("[Day 2  - part one ] The answer is {}", robot_farm_position.get_distance());

    let optimized = optimized_route(&program);
    let optiomized_robot_farm_position = apply_robot_program(&optimized);

    println!("[Day 2  - part two ] The answer is {}", optiomized_robot_farm_position.get_distance() + 6);
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[test]
    fn apply_robot_program_test_case1() {
        let program = "obbvb".chars().collect::<Vec<char>>();
        let robot_farm_position = apply_robot_program(&program);
        assert_eq!(robot_farm_position.get_distance(), 16)
    }

    #[test]
    fn apply_robot_program_test_case2() {
        let program = "vbgyor".chars().collect::<Vec<char>>();
        let robot_farm_position = apply_robot_program(&program);
        assert_eq!(robot_farm_position.get_distance(), 30)
    }

    #[test]
    fn apply_robot_program_test_case3() {
        let program = "vvvvvv".chars().collect::<Vec<char>>();
        let robot_farm_position = apply_robot_program(&program);
        assert_eq!(robot_farm_position.get_distance(), 35)
    }

    #[test]
    fn day_one_the_answer_part_two_case0() {
        let program = "rybryb".chars().collect::<Vec<char>>();
        let optimized = optimized_route(&program);
        let robot_farm_position = apply_robot_program(&optimized);
        assert_eq!(robot_farm_position.get_distance() + 6, 32)
    }

    #[test]
    fn day_one_the_answer_part_two_case1() {
        let program = "rvvvbg".chars().collect::<Vec<char>>();
        let optimized = optimized_route(&program);
        let robot_farm_position = apply_robot_program(&optimized);
        assert_eq!(robot_farm_position.get_distance() + 6, 33)
    }

    #[test]
    fn day_one_the_answer_part_two_case2() {
        let program = "groovyyoyo".chars().collect::<Vec<char>>();
        let optimized = optimized_route(&program);
        let robot_farm_position = apply_robot_program(&optimized);
        assert_eq!(robot_farm_position.get_distance() + 6, 55)
    }

    #[test]
    fn day_one_the_answer_part_two_case3() {
        let program = "roygbvroygbvroygbv".chars().collect::<Vec<char>>();
        let optimized = optimized_route(&program);
        let robot_farm_position = apply_robot_program(&optimized);
        assert_eq!(robot_farm_position.get_distance() + 6, 103)
    }
}