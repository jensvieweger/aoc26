fn parse_data(data: &Vec<String>) -> Option<Vec<Vec<bool>>> {
    let mut result:Vec<Vec<bool>> = Vec::new();

    for line in data {
        let mut row:Vec<bool> = Vec::new();
        for c in line.chars() {
            match c {
                '.' => row.push(false),
                '#' => row.push(true),
                _ => (),
            }
        }
        result.push(row);
    }
    Some(result)
}

pub fn get_day03(data: &Vec<String>) -> Option<u32> {
    let parsed_data = parse_data(data);
    if parsed_data.is_none() {
        return None;
    }

    let wood = parsed_data.unwrap();

    if wood.len() != wood[0].len() {
        println!("PANIC, wood isnt square!");
        return None
    }
// better:
/*
 let len = wood.len();
    wood.iter().enumerate().flat_map(|(x, row)| {
        row.iter().enumerate().filter_map(move |(y, &tree)| {
            tree.then(|| {
                (1..len - x.max(y))
                    .filter(move |&size| wood[x + size][y] && wood[x][y + size] && wood[x + size][y + size])
                    .count()
            })
        })
    }).sum::<usize>()
    */
    let mut count = 0;
    let len = wood.len();
    for x in 0..len-1 {
        for y in 0..len-1 {
            if wood[x][y] {
                //found tree
                let max_size = if x<y {len-y} else {len-x};
                for size in 1..max_size {
                    //println!("x: {:?}, y: {:?}, size: {:?}", x, y, size);
                    if wood[x+size][y] && wood[x][y+size] && wood[x+size][y+size] {
                        //println!("x: {:?}, y: {:?}, size: {:?}", x, y, size);
                        count +=1;
                    }
                }
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    fn fill_input1() -> Vec<String> {
        let mut data = Vec::new();
        // 1
        data.push("#...#".to_string());
        data.push(".....".to_string());
        data.push(".....".to_string());
        data.push(".....".to_string());
        data.push("#...#".to_string());

        data
    }

    fn fill_input2() -> Vec<String> {
        let mut data = Vec::new();
        // 1
        data.push(".#..#".to_string());
        data.push(".....".to_string());
        data.push(".....".to_string());
        data.push(".#..#".to_string());
        data.push(".....".to_string());

        data
    }

    fn fill_input3() -> Vec<String> {
        let mut data = Vec::new();
        // 1
        data.push(".....".to_string());
        data.push(".....".to_string());
        data.push(".##..".to_string());
        data.push(".##..".to_string());
        data.push(".....".to_string());

        data
    }

    fn fill_input4() -> Vec<String> {
        let mut data = Vec::new();
        // 1
        data.push("#.###".to_string());
        data.push(".##.#".to_string());
        data.push("##.##".to_string());
        data.push(".#.#.".to_string());
        data.push(".##.#".to_string());

        data
    }
    
    fn fill_input5() -> Vec<String> {
        let mut data = Vec::new();
        // 4
        data.push("#..#".to_string());
        data.push(".##.".to_string());
        data.push(".##.".to_string());
        data.push("#..#".to_string());

        data
    }

    fn fill_input6() -> Vec<String> {
        let mut data = Vec::new();
        // 4
        data.push("#...#".to_string());
        data.push(".....".to_string());
        data.push("..#.#".to_string());
        data.push(".....".to_string());
        data.push("#.#.#".to_string());

        data
    }

    fn fill_input7() -> Vec<String> {
        let mut data = Vec::new();
        // 4        
        data.push("#...#..".to_string());
        data.push(".......".to_string());
        data.push("..#...#".to_string());
        data.push(".......".to_string());
        data.push("#...#..".to_string());
        data.push(".......".to_string());
        data.push("..#...#".to_string());

        data
    }

    fn fill_input8() -> Vec<String> {
        let mut data = Vec::new();
        // 4        
        data.push(".##..".to_string());
        data.push(".##.#".to_string());
        data.push(".....".to_string());
        data.push("#.##.".to_string());
        data.push("..##.".to_string());

        data
    }

    fn fill_input9() -> Vec<String> {
        let mut data = Vec::new();
        // 5
        data.push("#.#.#".to_string());
        data.push(".....".to_string());
        data.push("#.#.#".to_string());
        data.push(".....".to_string());
        data.push("#.#.#".to_string());

        data
    }

    fn fill_input10() -> Vec<String> {
        let mut data = Vec::new();
        // 30        
        data.push("#####".to_string());
        data.push("#####".to_string());
        data.push("#####".to_string());
        data.push("#####".to_string());
        data.push("#####".to_string());

        data
    }


    #[test]
    fn test_parse_data() {
        let data = fill_input1();

        let parsed_data = parse_data(&data);

        assert_eq!(parsed_data.is_none(), false);

        let final_data=parsed_data.unwrap();
        // #...#
        // .....
        // .....
        // .....
        // #...#

        assert_eq!(final_data.iter().flatten().filter(|&n| *n ==true).count(),4);
        assert_eq!(final_data[0][0], true);
        assert_eq!(final_data[4][0], true);
        assert_eq!(final_data[0][4], true);
        assert_eq!(final_data[4][4], true);
    }

    #[test]
    fn test_get_day() {
        {
            let data = fill_input1();

            let day = get_day03(&data);

            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 1);
        }
        {
            let data = fill_input2();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 1);
        }
        {
            let data = fill_input3();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 1);
        }
        {
            let data = fill_input4();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 1);
        }
        {
            let data = fill_input5();

            let day = get_day03(&data);

            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 2);
        }
        {
            let data = fill_input6();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 2);
        }
        {
            let data = fill_input7();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 2);
        }
        {
            let data = fill_input8();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 2);
        }
        {
            let data = fill_input9();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 5);
        }
        {
            let data = fill_input10();
    
            let day = get_day03(&data);
    
            assert_eq!(day.is_none(), false);
            assert_eq!(day.unwrap(), 30);
        }
                        
    }

}
