use std::{collections::HashSet, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day05.txt")?;

    let buttons: Vec<&str> = content
        .split_ascii_whitespace()
        .map(|b| &b[1..(b.len() - 1)])
        .collect();

    let mut numbers = HashSet::new();
    let mut display = vec![0];
    next_button(&mut display, &buttons, &mut numbers);

    let sum: usize = numbers.iter().map(|n| *n as usize).sum();
    println!("{sum}");

    Ok(())
}

fn next_button(display: &Vec<u32>, buttons: &[&str], numbers: &mut HashSet<u32>) {
    for button in buttons {
        let mut d2 = display.clone();
        let display_changed = apply_button(&mut d2, button);
        if !display_changed {
            continue;
        }
        let number = display_to_number(&d2);
        if numbers.insert(number) {
            // println!("{d2:?} -> adding {number}");
        } else {
            // println!("{d2:?} -> {number} already calculated, stopping here");
            continue;
        }
        next_button(&d2, buttons, numbers);
        // println!("checking combination {combination:?}");
    }
}

fn apply_button(display: &mut Vec<u32>, button: &str) -> bool {
    match &button[0..1] {
        "b" => {
            if display.len() == 1 && display[0] == 0 {
                false
            } else {
                display.pop();
                if display.is_empty() {
                    display.push(0);
                }
                true
            }
        }
        "o" => {
            if display.len() == 1 && display[0] == 0 {
                return false;
            }
            let number = display_to_number(&display);
            let oct_string = format!("{number:o}");
            if oct_string.len() > 4 {
                // fancy microwaves allow 4 digits only
                return false;
            }
            display_set_number(display, number);
            display.clear();
            for c in oct_string.chars() {
                display.push(c.to_digit(10).unwrap());
            }
            true
        }
        "*" => {
            // multiply
            if display.len() == 1 && display[0] == 0 {
                return false;
            }
            let factor = button[1..].parse::<u32>().unwrap();
            let number = display_to_number(&display);
            let product = number * factor;
            if product > 9999 {
                // fancy microwaves allow 4 digits only
                return false;
            }
            display_set_number(display, product);
            true
        }
        "/" => {
            // division
            if display.len() == 1 && display[0] == 0 {
                return false;
            }
            let divisor = button[1..].parse::<u32>().unwrap();
            let number = display_to_number(&display);
            let quotient = number / divisor;
            display_set_number(display, quotient);
            true
        }
        _ => {
            if button.len() == 1 {
                // single digit
                let v = button[0..1].parse().unwrap();
                if display.len() == 1 && display[0] == 0 {
                    display[0] = v;
                } else if display.len() == 4 {
                    // fancy microwaves allow 4 digits only
                    return false;
                } else {
                    display.push(v);
                }
                true
            } else if button.contains("->") {
                // replacement
                let mut split = button.split("->");
                let a = split.next().unwrap().parse().unwrap();
                let b = split.next().unwrap().parse().unwrap();
                let mut changed = false;
                for i in 0..display.len() {
                    if display[i] == a {
                        display[i] = b;
                        changed = true;
                    }
                }
                changed
            } else {
                panic!("unknown button");
            }
        }
    }
}

fn display_set_number(display: &mut Vec<u32>, number: u32) {
    display.clear();
    for c in number.to_string().chars() {
        display.push(c.to_digit(10).unwrap());
    }
}

fn display_to_number(display: &[u32]) -> u32 {
    // println!("trying to display {display:?}");
    display
        .iter()
        .copied()
        .reduce(|acc, e| acc * 10 + e)
        .unwrap()
}
