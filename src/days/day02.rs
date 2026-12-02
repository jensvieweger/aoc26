fn parse_data(data: &Vec<String>) -> Option<Vec<usize>> {
    let mut result:Vec<usize> = Vec::new();

    for line in data {
        for c in line.chars() {
            match c {
                'r' => result.push(1),
                'o' => result.push(2),
                'y' => result.push(3),
                'g' => result.push(4),
                'b' => result.push(5),
                'v' => result.push(6),
                _ => (),
            }
        }
    }
    Some(result)
}

fn rearrange(program: & mut Vec<usize>){
    program.iter_mut().map(|v| *v = if *v == 1 {7} else {*v} ).count();
    program.sort();
    program.reverse();
    program.iter_mut().map(|v| *v = if *v == 7 {1} else {*v} ).count();
}

//roygbv
//123456
pub fn get_day02(data: &Vec<String>, part_two:bool) -> Option<usize> {
    let parsed_data = parse_data(data);
    if parsed_data.is_none() {
        return None;
    }
    let mut program = parsed_data.unwrap();
    let mut pos: usize = 1;
    let mut dist = 0;

    if part_two {
        rearrange(&mut program);
    }
    for next_wp in program {
        if next_wp <= pos {
            dist += 6+next_wp-pos;
        } else {
            dist+=next_wp-pos;
        }
        pos = next_wp;
    }
    Some(dist)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    fn fill_input() -> Vec<String> {
        let mut data = Vec::new();
        
        data.push("obbvb".to_string());

        data
    }

    #[test]
    fn test_parse_data() {
        let data = fill_input();

        let parsed_data = parse_data(&data);

        assert_eq!(parsed_data.is_none(), false);

        let final_data=parsed_data.unwrap();
        let expected_data:Vec<usize> = vec![2, 5, 5, 6, 5];
        assert_eq!(final_data, expected_data);
    }

    #[test]
    fn test_rearrange() {
        let data = fill_input();

        let parsed_data = parse_data(&data);

        assert_eq!(parsed_data.is_none(), false);

        let mut final_data=parsed_data.unwrap();
        
        rearrange(&mut final_data);
        let expected_data:Vec<usize> = vec![6, 5, 5, 5, 2];
        assert_eq!(final_data, expected_data);
    }

    #[test]
    fn test_get_day() {
        let data = fill_input();

        // part one
        let day = get_day02(&data, false);

        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 16);

        let data2 = vec!["roygbv".to_string()];
        let day = get_day02(&data2, false);
        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 11);

        let data3 = vec!["vbgyor".to_string()];
        let day = get_day02(&data3, false);
        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 30);

        let data4 = vec!["vvvvvv".to_string()];
        let day = get_day02(&data4, false);

        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 35);

        // part two
        let data5 = vec!["rybryb".to_string()];
        let day = get_day02(&data5, true);
        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 32);

        let data6 = vec!["vrvbvg".to_string()];
        let day = get_day02(&data6, true);
        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 33);

        let data7 = vec!["groovyyoyo".to_string()];
        let day = get_day02(&data7, true);

        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 55);

        let data8 = vec!["roygbvroygbvroygbv".to_string()];
        let day = get_day02(&data8, true);

        assert_eq!(day.is_none(), false);
        assert_eq!(day.unwrap(), 103);
    }

}