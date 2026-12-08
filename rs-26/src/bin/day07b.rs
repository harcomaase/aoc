use std::{
    collections::{HashMap, HashSet},
    fs,
};

enum Equation {
    Assignment {
        sequence: String,
        value: (i64, i64),
    },
    Relative {
        sequence: String,
        diff: (i64, i64),
        other: String,
    },
    Between {
        sequence: String,
        other_a: String,
        other_b: String,
    },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day07.txt")?;

    let (seq_to_coords, lines_with_unknowns) = read_what_is_possible(&content);
    //TODO: Gauss is calling...


    let mut leftover_lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();

    let mut looking_for = HashSet::new();
    looking_for.insert("X".to_string());
    let mut found = HashSet::new();
    loop {
        let looking_for_before = looking_for.clone();
        let mut lines_to_remove = Vec::new();
        for (i, line) in leftover_lines.iter().enumerate() {
            let (sequence, rest) = line
                .split_once(' ')
                .map(|(a, b)| (a.to_string(), b))
                .unwrap();
            if rest.starts_with("is at") {
                if looking_for.remove(&sequence) {
                    found.insert(sequence);
                    lines_to_remove.push(i);
                    println!("{line}");
                }
            } else if rest.starts_with("is between") {
                let (seq_a, seq_b) = rest[11..]
                    .split_once(" and ")
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .unwrap();
                if looking_for.remove(&sequence) {
                    found.insert(sequence);
                    if !found.contains(&seq_a) {
                        looking_for.insert(seq_a);
                    }
                    if !found.contains(&seq_b) {
                        looking_for.insert(seq_b);
                    }
                } else if looking_for.remove(&seq_a) {
                    found.insert(seq_a);
                    if !found.contains(&sequence) {
                        looking_for.insert(sequence);
                    }
                    if !found.contains(&seq_b) {
                        looking_for.insert(seq_b);
                    }
                } else if looking_for.remove(&seq_b) {
                    found.insert(seq_b);
                    if !found.contains(&seq_a) {
                        looking_for.insert(seq_a);
                    }
                    if !found.contains(&sequence) {
                        looking_for.insert(sequence);
                    }
                } else {
                    continue;
                }
                lines_to_remove.push(i);
                println!("{line}");
            } else {
                let (_diff, seq_other) = rest[3..]
                    .split_once(" from ")
                    .map(|(a, b)| (a, b.to_string()))
                    .unwrap();
                if looking_for.remove(&sequence) {
                    found.insert(sequence);
                    if !found.contains(&seq_other) {
                        looking_for.insert(seq_other);
                    }
                } else if looking_for.remove(&seq_other) {
                    found.insert(seq_other);
                    if !found.contains(&sequence) {
                        looking_for.insert(sequence);
                    }
                } else {
                    continue;
                }
                lines_to_remove.push(i);
                println!("{line}");
            }
        }
        println!("removing {} lines", lines_to_remove.len());
        for i in lines_to_remove.drain(..).rev() {
            leftover_lines.swap_remove(i);
        }
        if let Some((sx, sy)) = seq_to_coords.get("X") {
            println!("{sx},{sy}");
            break;
        }
        let mut known_to_remove = Vec::new();
        for looky in &looking_for {
            if let Some(v) = seq_to_coords.get(looky) {
                println!("  # {looky} is known: {v:?}");
                known_to_remove.push(looky.to_string());
            }
        }
        for r in known_to_remove {
            looking_for.remove(&r);
        }
        println!("looking_for: {looking_for:?}");
        if looking_for_before == looking_for {
            panic!("nothing changes anymore");
        }
        if looking_for.is_empty() {
            panic!("nothing new, stopping");
        }
    }

    Ok(())
}

fn read_what_is_possible(content: &str) -> (HashMap<String, (i64, i64)>, Vec<String>) {
    let mut seq_to_coords = HashMap::new();
    let mut left: Vec<&str> = content.lines().collect();
    loop {
        let prev_len = seq_to_coords.len();
        let mut still_left = Vec::new();
        for line in &left {
            let (sequence, rest) = line
                .split_once(' ')
                .map(|(a, b)| (a.to_string(), b))
                .unwrap();
            if rest.starts_with("is at") {
                let (x, y) = read_coords(&rest[6..]);
                seq_to_coords.insert(sequence, (x, y));
            } else if rest.starts_with("is between") {
                let (seq_a, seq_b) = rest[11..].split_once(" and ").unwrap();
                let (x, y) = match (seq_to_coords.get(seq_a), seq_to_coords.get(seq_b)) {
                    (Some((seq_a_x, seq_a_y)), Some((seq_b_x, seq_b_y))) => {
                        ((seq_a_x + seq_b_x) / 2, (seq_a_y + seq_b_y) / 2)
                    }
                    _ => {
                        still_left.push(*line);
                        continue;
                    }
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
        left = still_left;
        if seq_to_coords.len() == prev_len {
            break;
        }
    }
    (seq_to_coords, left.iter().map(|l| l.to_string()).collect())
}

fn read_coords(raw: &str) -> (i64, i64) {
    raw.split_once(',')
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}
