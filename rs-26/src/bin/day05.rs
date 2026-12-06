use std::{collections::HashSet, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day05.txt")?;

    let buttons: Vec<&str> = content
        .split_ascii_whitespace()
        .map(|b| &b[1..(b.len() - 1)])
        .collect();

    let mut numbers = HashSet::new();
    let combinations = build_combinations(&buttons);
    for combination in combinations {
        let mut display = vec![0];
        for button in combination {
            match &button[0..1] {
                "b" => {
                    if display.len() == 1 && display[0] == 0 {
                        continue;
                    } else {
                        display.pop();
                        if display.is_empty() {
                            display.push(0);
                        }
                    }
                }
                "o" => {
                    if display.len() == 1 && display[0] == 0 {
                        continue;
                    }
                    let number = display_to_number(&display);
                    let oct_string = format!("{number:o}");
                    display_set_number(&mut display, number);
                    display.clear();
                    for c in oct_string.chars() {
                        display.push(c.to_digit(10).unwrap());
                    }
                }
                "*" => {
                    // multiply
                    if display.len() == 1 && display[0] == 0 {
                        continue;
                    }
                    let factor = button[1..].parse::<u32>().unwrap();
                    let number = display_to_number(&display);
                    let product = number * factor;
                    display_set_number(&mut display, product);
                }
                "/" => {
                    // division
                    if display.len() == 1 && display[0] == 0 {
                        continue;
                    }
                    let divisor = button[1..].parse::<u32>().unwrap();
                    let number = display_to_number(&display);
                    let quotient = number / divisor;
                    display_set_number(&mut display, quotient);
                }
                _ => {
                    if button.len() == 1 {
                        // single digit
                        let v = button[0..1].parse().unwrap();
                        if display.len() == 1 && display[0] == 0 {
                            display[0] = v;
                        } else {
                            display.push(v);
                        }
                    } else if button.contains("->") {
                        // replacement
                        let mut split = button.split("->");
                        let a = split.next().unwrap().parse().unwrap();
                        let b = split.next().unwrap().parse().unwrap();
                        for i in 0..display.len() {
                            if display[i] == a {
                                display[i] = b;
                            }
                        }
                    } else {
                        panic!("unknown button");
                    }
                }
            }
        }
        let number = display_to_number(&display);
        numbers.insert(number);
    }

    let sum: u32 = numbers.iter().sum();
    println!("{sum}");

    Ok(())
}

fn display_set_number(display: &mut Vec<u32>, number: u32) {
    display.clear();
    for c in number.to_string().chars() {
        display.push(c.to_digit(10).unwrap());
    }
}

fn display_to_number(display: &[u32]) -> u32 {
    display
        .iter()
        .copied()
        .reduce(|acc, e| acc * 10 + e)
        .unwrap()
}

fn build_combinations<'a>(buttons: &'a [&'a str]) -> Vec<Vec<&'a str>> {
    let mut combinations = Vec::new();
    for b1 in buttons {
        combinations.push(vec![*b1]);
        for b2 in buttons {
            combinations.push(vec![*b1, *b2]);
            for b3 in buttons {
                combinations.push(vec![*b1, *b2, *b3]);
            }
        }
    }
    combinations
}
