use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day01.txt")?;
    let mut ids_to_count: HashMap<usize, usize> = HashMap::new();
    content
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .for_each(|id| {
            ids_to_count
                .entry(id)
                .and_modify(|c| {
                    *c += 1;
                })
                .or_insert(1);
        });
    let mut as_list: Vec<(usize, usize)> = ids_to_count.into_iter().collect();
    as_list.sort_by(|a, b| a.1.cmp(&b.1));

    let result = as_list
        .into_iter()
        .take(3)
        .map(|(id, _count)| id)
        .reduce(|a, b| a * b)
        .unwrap();

    println!("{result}");

    Ok(())
}
