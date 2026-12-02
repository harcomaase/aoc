use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];

    let content = fs::read_to_string("inputs/day02.txt")?;

    let mut cur = 0;
    for waypoint in content.trim().chars() {
        loop {
            cur += 1;
            let position = order[cur % order.len()];
            if position == waypoint {
                break;
            }
        }
    }

    println!("{cur}");

    Ok(())
}
