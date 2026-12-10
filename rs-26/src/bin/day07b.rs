use std::{
    collections::{HashMap, HashSet},
    fs,
};

#[derive(Debug)]
enum Equation {
    Relative {
        diff: (i64, i64),
        other: String,
    },
    Between {
        other_a: String,
        other_b: String,
    },
}

#[derive(Debug)]
enum Value {
    Coords((i64, i64)),
    Equation(Equation),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day07.txt")?;

    let mut seq_to_values = read_what_is_possible(&content);
    //TODO: Gauss is calling...

        // look at not-yet calculated sequences, replace single Equations with known values
        // let mut updated=Vec::new();
    for (sequence, value) in &seq_to_values {
        println!("{sequence} => {value:?}");
        let Value::Equation(equation) = value else {
            continue;
        };
        // there is only one equation with two unknowns
        let Equation::Between { other_a, other_b } = equation else {
            continue;
        };
        // if let Some(Value::Coords((x,y)))=seq_to_values.get(other_a) {
        //     updated.push(Equation::Between { other_a: Value::Coords((*x,*y)), other_b: other_b.to_string() });
        // }
    }


    Ok(())
}

fn read_what_is_possible(content: &str) -> HashMap<String, Value> {
    let mut seq_to_values = HashMap::new();
    let mut left: Vec<&str> = content.lines().collect();
    let mut last_run = false;
    loop {
        let prev_len = seq_to_values.len();
        let mut still_left = Vec::new();
        for line in &left {
            let (sequence, rest) = line
                .split_once(' ')
                .map(|(a, b)| (a.to_string(), b))
                .unwrap();
            if rest.starts_with("is at") {
                let (x, y) = read_coords(&rest[6..]);
                seq_to_values.insert(sequence, Value::Coords((x, y)));
            } else if rest.starts_with("is between") {
                let (seq_a, seq_b) = rest[11..].split_once(" and ").unwrap();
                if last_run {
                    // last run collects lines with unknown variables into Equations
                    seq_to_values.insert(
                        sequence.clone(),
                        Value::Equation(Equation::Between {
                            other_a: seq_a.to_string(),
                            other_b: seq_b.to_string(),
                        }),
                    );
                }
                let (x, y) = match (seq_to_values.get(seq_a), seq_to_values.get(seq_b)) {
                    (
                        Some(Value::Coords((seq_a_x, seq_a_y))),
                        Some(Value::Coords((seq_b_x, seq_b_y))),
                    ) => ((seq_a_x + seq_b_x) / 2, (seq_a_y + seq_b_y) / 2),
                    _ => {
                        still_left.push(*line);
                        continue;
                    }
                };
                // println!("'{sequence}' between '{seq_a}' and '{seq_b}' -> at ({x}|{y})");
                seq_to_values.insert(sequence, Value::Coords((x, y)));
            } else {
                let (diff, seq_other) = rest[3..].split_once(" from ").unwrap();
                let (dx, dy) = read_coords(diff);
                if last_run {
                    // last run collects lines with unknown variables into Equations
                    seq_to_values.insert(sequence.clone(), Value::Equation(Equation::Relative { diff: (dx,dy), other: seq_other.to_string() }));
                }
                if let Some(Value::Coords((seq_o_x, seq_o_y))) = seq_to_values.get(seq_other) {
                    let (x, y) = (*seq_o_x + dx, *seq_o_y + dy);
                    // println!("'{sequence}' diff: ({dx}|{dy}) from '{seq_other}' -> at ({x}|{y})");
                    seq_to_values.insert(sequence, Value::Coords((x, y)));
                }
            }
        }
        left = still_left;
        if last_run {
            break;
        }
        if seq_to_values.len() == prev_len {
            last_run = true;
        }
    }
    seq_to_values
}

fn read_coords(raw: &str) -> (i64, i64) {
    raw.split_once(',')
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}
