use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let order = ['r', 'o', 'y', 'g', 'b', 'v'];

    let content = fs::read_to_string("inputs/day02.txt")?;
    let mut waypoint_bag = HashMap::new();
    for c in content.trim().chars() {
        waypoint_bag
            .entry(c)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut cur = 0;
    while !waypoint_bag.is_empty() {
        let cur_pos_index = cur % order.len();
        for i in 0..order.len() {
            // walk order of waypoints backwards, to find furthest possible movement
            let next_pos_index = {
                if i > cur_pos_index {
                    order.len() - (i - cur_pos_index)
                } else {
                    cur_pos_index - i
                }
            };
            let next_pos = order[next_pos_index];
            if let Some(amount_of_waypoints) = waypoint_bag.remove(&next_pos)
                && amount_of_waypoints > 0
            {
                // There are still waypoints for that distance, use all at once. The first distance
                // needs to be calculated, the remaining ones are max distance.
                let first_distance = order.len() - i;
                cur += first_distance;
                let remaining_distance = order.len() * (amount_of_waypoints - 1);
                cur += remaining_distance;
                break;
            }
        }
    }

    println!("{cur}");

    Ok(())
}
