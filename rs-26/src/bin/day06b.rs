use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day06.txt")?;

    let lights_to_connections = input_to_light_connections(content);

    // algo:
    // - find corners
    // - build coordinate systems with lights (all different rotated/mirrored variants)
    // - project coordinates with given values

    let lots_of_coords = build_coords(&lights_to_connections);

    // projection algo:
    // - set coords of first point
    // - update grid coordinates
    // - check whether p2 and p3 match
    // - if yes: nice
    //   else: try next grid

    let p1 = (47, 30);
    let p2 = (29, 59);
    let p3 = (56, 35);
    // let p1 = (11, 20);
    // let p2 = (10, 22);
    // let p3 = (12, 20);

    for coords in lots_of_coords {
        let initial_p1 = coords
            .iter()
            .find(|(_, id)| **id == 1)
            .map(|(k, _)| *k)
            .unwrap();

        let diff = (p1.0 - initial_p1.0, p1.1 - initial_p1.1);
        let updated_coords = update_coords(&coords, diff);
        let p2_fits = updated_coords.get(&p2).is_some_and(|light| *light == 2);
        let p3_fits = updated_coords.get(&p3).is_some_and(|light| *light == 3);
        if p2_fits && p3_fits {
            let target_coords = updated_coords
                .iter()
                .find(|(_, v)| **v == 2026)
                .map(|(k, _)| *k)
                .unwrap();
            println!("{},{}", target_coords.0, target_coords.1);
            break;
        }
        // try next possibility
    }

    Ok(())
}

fn update_coords(coords: &HashMap<(i64, i64), i64>, diff: (i64, i64)) -> HashMap<(i64, i64), i64> {
    let mut updated_coords = HashMap::new();
    for ((x, y), light) in coords {
        updated_coords.insert((*x + diff.0, *y + diff.1), *light);
    }
    updated_coords
}

fn get_non_visited_neighbours(
    light: i64,
    lights_to_connections: &HashMap<i64, HashSet<i64>>,
    coords: &HashMap<(i64, i64), i64>,
) -> Vec<i64> {
    lights_to_connections
        .get(&light)
        .unwrap()
        .iter()
        .copied()
        .filter(|neighbour| coords.values().position(|l| *l == *neighbour).is_none())
        .collect()
}

fn is_visited(potential_light: i64, coords: &HashMap<(i64, i64), i64>) -> bool {
    coords
        .values()
        .position(|visited_light| *visited_light == potential_light)
        .is_some()
}

fn input_to_light_connections(content: String) -> HashMap<i64, HashSet<i64>> {
    let mut wires: HashMap<i64, HashSet<i64>> = HashMap::new();
    for line in content.lines() {
        let mut split = line.split('-');
        let a = split.next().unwrap().parse().unwrap();
        let bs: Vec<i64> = split
            .next()
            .unwrap()
            .split(',')
            .map(|v| v.parse().unwrap())
            .collect();
        for b in bs {
            link(&mut wires, a, b);
            link(&mut wires, b, a);
        }
    }
    wires
}

fn link(wires: &mut HashMap<i64, HashSet<i64>>, a: i64, b: i64) {
    wires
        .entry(a)
        .and_modify(|v| {
            v.insert(b);
        })
        .or_insert({
            let mut v = HashSet::new();
            v.insert(b);
            v
        });
}

fn build_coords(
    lights_to_connections: &HashMap<i64, HashSet<i64>>,
) -> Vec<HashMap<(i64, i64), i64>> {
    let mut all_the_coords = Vec::new();
    let corner_lights: Vec<i64> = lights_to_connections
        .iter()
        .filter(|(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .collect();
    for corner_light in corner_lights {
        let second_lights = lights_to_connections.get(&corner_light).unwrap();
        for second_light in second_lights {
            let c = build_coords_from(lights_to_connections, corner_light, *second_light);
            all_the_coords.push(c);
        }
    }
    all_the_coords
}

fn build_coords_from(
    lights_to_connections: &HashMap<i64, HashSet<i64>>,
    corner_light: i64,
    second_light: i64,
) -> HashMap<(i64, i64), i64> {
    let mut coords = HashMap::new();
    let mut x = 0;
    let mut y = 0;
    coords.insert((x, y), corner_light);

    // start in one direction, ignore the other
    let mut last_light = second_light;
    x += 1;
    coords.insert((x, y), last_light);

    let mut rev = false;
    let mut last_line = false;
    let mut last_was_corner = false;
    loop {
        let potential_next_lights =
            get_non_visited_neighbours(last_light, &lights_to_connections, &coords);
        let (next, was_corner) = match potential_next_lights.len() {
            0 => break,
            1 => {
                // last light was a corner, so now there is only one non-visited possible light...
                // but: could also be the last line
                {
                    if last_was_corner {
                        // last line!
                        last_line = true;
                    }
                    (potential_next_lights[0], !last_line)
                }
            }
            2 => {
                // need to look at neighbours of potential next lights
                let n1 = potential_next_lights[0];
                let n2 = potential_next_lights[1];
                let nn1 = get_non_visited_neighbours(n1, &lights_to_connections, &coords);
                let nn2 = get_non_visited_neighbours(n2, &lights_to_connections, &coords);
                match (nn1.len(), nn2.len()) {
                    // non-corner cases for other-than-the-last-or-second-last-line lines
                    (2, 3) => (n1, false),
                    (3, 2) => (n2, false),
                    // corner, but need to collect corner, too, so do not signal `was_corner` yet
                    (1, 3) => (n1, false),
                    (3, 1) => (n2, false),
                    // second last line, the one with more visited neighbours is correct
                    (1, 2) | (2, 1) | (2, 2) => {
                        // here we will check the number of visited neighbours for the candidates,
                        // the one with more visited neighbours wins
                        let n1_visited_neighbours = lights_to_connections
                            .get(&n1)
                            .unwrap()
                            .iter()
                            .filter(|l| is_visited(**l, &coords))
                            .count();
                        let n2_visited_neighbours = lights_to_connections
                            .get(&n2)
                            .unwrap()
                            .iter()
                            .filter(|l| is_visited(**l, &coords))
                            .count();
                        match (n1_visited_neighbours, n2_visited_neighbours) {
                            (1, 2) => (n2, false),
                            (2, 1) => (n1, false),
                            _ => panic!(
                                "visited neighbours fail, {n1_visited_neighbours}, {n2_visited_neighbours}"
                            ),
                        }
                    }
                    _ => panic!("{nn1:?}, {nn2:?}"),
                }
            }
            _ => panic!("potential_next_lights={potential_next_lights:?}"),
        };

        if was_corner {
            y += 1;
            rev = !rev;
        } else {
            if rev {
                x -= 1;
            } else {
                x += 1;
            }
        }
        coords.insert((x, y), next);
        last_light = next;
        last_was_corner = was_corner;
    }
    coords
}
