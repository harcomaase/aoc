use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day07.txt")?;

    let mut seq_to_coords = HashMap::new();
    // first pass: collect direct assignments
    for line in content.lines() {
        let (sequence, rest) = line.split_once(' ').unwrap();
        if !rest.starts_with("is at") {
            continue;
        }
        let (x, y) = read_coords(&rest[6..]);
        seq_to_coords.insert(sequence, (x, y));
    }
    // println!("{seq_to_coords:?}");

    // next: check which other things are now solveable
    loop {
        let prev_len = seq_to_coords.len();
        for line in content.lines() {
            let (sequence, rest) = line.split_once(' ').unwrap();
            if rest.starts_with("is at") {
                continue;
            } else if rest.starts_with("is between") {
                let (seq_a, seq_b) = rest[11..].split_once(" and ").unwrap();
                let (x, y) = match (seq_to_coords.get(seq_a), seq_to_coords.get(seq_b)) {
                    (Some((seq_a_x, seq_a_y)), Some((seq_b_x, seq_b_y))) => {
                        ((seq_a_x + seq_b_x) / 2, (seq_a_y + seq_b_y) / 2)
                    }
                    _ => continue,
                };
                // println!("'{sequence}' between '{seq_a}' and '{seq_b}' -> at ({x}|{y})");
                seq_to_coords.insert(sequence, (x, y));
            } else {
                let (diff, seq_other) = rest[3..].split_once(" from ").unwrap();
                let (dx, dy) = read_coords(diff);
                if let Some((seq_o_x, seq_o_y)) = seq_to_coords.get(seq_other) {
                    let (x, y) = (*seq_o_x + dx, *seq_o_y + dy);
                    // println!("'{sequence}' diff: ({dx}|{dy}) from '{seq_other}' -> at ({x}|{y})");
                    seq_to_coords.insert(sequence, (x, y));
                }
            }
        }
        if let Some((sx, sy)) = seq_to_coords.get("SHOVEL") {
            println!("{sx},{sy}");
            break;
        }
        if seq_to_coords.len() == prev_len {
            panic!("nothing new, stopping");
        }
    }

    Ok(())
}

fn read_coords(raw: &str) -> (i64, i64) {
    raw.split_once(',')
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}
