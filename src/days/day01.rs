use std::collections::HashMap;

fn parse_data(data: &Vec<String>) -> Option<Vec<i32>> {
    let mut result:Vec<i32> = Vec::new();

    for line in data {
        result.push(line.parse().unwrap());
    }
    Some(result)
}

pub fn get_day01(data: &Vec<String>, part_two:bool) -> Option<i32> {
    let parsed_data = parse_data(data);
    if parsed_data.is_none() {
        return None;
    }


    let ids = parsed_data.unwrap();

    let mut m: HashMap<i32, usize> = HashMap::new();
    for id in ids {
        *m.entry(id).or_default() += 1;
    }
    let mut entries: Vec<_> = m.into_iter().collect();
    entries.sort_by_key(|entry| entry.1);

    if !part_two {
        entries.reverse();
    }

    let result = entries[0].0 * entries[1].0 *entries[2].0;
    
    Some(result)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    fn fill_input() -> Vec<String> {
        let mut data = Vec::new();
        
        data.push("57".to_string());
        data.push("57".to_string());
        data.push("55".to_string());
        data.push("57".to_string());
        data.push("76".to_string());
        data.push("78".to_string());
        data.push("57".to_string());
        data.push("45".to_string());
        data.push("43".to_string());
        data.push("78".to_string());
        data.push("43".to_string());
        data.push("76".to_string());
        data.push("43".to_string());
        data.push("78".to_string());
        data.push("57".to_string());
        data.push("45".to_string());
        data.push("57".to_string());
        data.push("76".to_string());
        data.push("43".to_string());
        data.push("43".to_string());
        data.push("76".to_string());

        data
    }

    #[test]
    fn test_parse_data() {
        {
        let data = fill_input();

        let parsed_data = parse_data(&data);

        assert_eq!(parsed_data.is_none(), false);

        let final_data=parsed_data.unwrap();

        let expected_data:Vec<i32> = vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76];
        assert_eq!(final_data, expected_data);
        }
    }

    #[test]
    fn test_get_day() {
        let data = fill_input();

        let day = get_day01(&data, false);

        assert_eq!(day.is_none(), false);

        let solution = day.unwrap();

        assert_eq!(solution, 186276);

    }

    #[test]
    fn test_get_day_part_two() {
        let data = fill_input();

        let day = get_day01(&data, true);

        assert_eq!(day.is_none(), false);

        let solution = day.unwrap();

        assert_eq!(solution, 193050);

    }
}