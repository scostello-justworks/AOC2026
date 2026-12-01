use std::env;
use std::fs::File;
use std::io::{Error, BufRead, BufReader};

fn main() -> Result<(), Error> {
    let all_args: Vec<String> = env::args().collect();
    let args = &all_args[1..];
    let default_path = String::from("example_case");
    let path = &args.get(0).unwrap_or(&default_path);
    let default_direction = String::from("desc");
    let direction = &args.get(1).unwrap_or(&default_direction);
    let result = solve_puzzle(&path, &direction)?;
    println!("puzzle one is {}", result);
    Ok(())
}

fn read_lines(path: &str) -> Result<impl Iterator<Item = Result<String, Error>>, Error> {
    Ok(BufReader::new(File::open(path)?).lines())
}

fn solve_puzzle(path: &str, direction: &str) -> Result<i32, Error> {
    let mut id_count_tuples: Vec<(String, i32)> = Vec::new();
    for line in read_lines(&path)? {
        let id = line?;
        match id_count_tuples.iter_mut().find(|id_count_tuple| id_count_tuple.0 == id) {
            Some(id_count_tuple) => id_count_tuple.1 += 1,
            None =>  id_count_tuples.push((id.clone(), 1)),
        };
    }

    id_count_tuples.sort_by(|a, b| if direction == "asc" { a.1.cmp(&b.1) } else { b.1.cmp(&a.1) });
    let mut result: i32 = 0;
    for id_count_tuple in id_count_tuples.iter().take(3) {
        let id: i32 = id_count_tuple.0.parse().unwrap_or(0);
        println!("id {}, count {}", id, id_count_tuple.1);
        result = if result > 0 { result * id } else { id }
    }
    Ok(result)
}