use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day06-test.txt")?;

    let lights_to_connections = input_to_light_connections(content);
    println!("{lights_to_connections:?}");

    // algo:
    // - find corner
    // - build coordinate system with lights
    // - project coordinates with given values

    let mut coords = HashMap::new();
    let mut x = 0;
    let mut y = 0;
    let corner_light = lights_to_connections
        .iter()
        .find(|(_k, v)| v.len() == 2)
        .map(|(k, _v)| *k)
        .unwrap();
    coords.insert((x, y), corner_light);
    println!("corner: {corner_light}");

    // start in one direction, ignore the other
    let mut next_light = lights_to_connections
        .get(&corner_light)
        .unwrap()
        .iter()
        .next()
        .copied()
        .unwrap();
    x += 1;

    let mut rev = false;
    loop {
        println!("next_light: {next_light}");

        let potential_next_lights: Vec<usize> = lights_to_connections
            .get(&next_light)
            .unwrap()
            .iter()
            .filter(|potential_light| is_visited(**potential_light, &coords))
            .copied()
            .collect();
        //TODO: fix here, determine corner
        let (next,is_corner)= match potential_next_lights.len() {
            1 => {
                // next light found directly
                //TODO
                potential_next_lights[0]
            }
            2 => {
                // need to look at neighbours of potential next lights
                let n1 = potential_next_lights[0];
                let n2 = potential_next_lights[1];
                let nn1 = lights_to_connections.get(&n1).unwrap();
                let nn2 = lights_to_connections.get(&n2).unwrap();
                match (nn1.len(), nn2.len()) {
                    (2, 3) => n1,
                    (3, 2) => n2,
                    _ => panic!("{nn1:?}, {nn2:?}"),
                }
            }
            _ => panic!("potential_next_lights={potential_next_lights:?}"),
        };

        match lights_to_connections
            .get(&next_light)
            .unwrap()
            .iter()
            .filter(|potential_light| {
                coords
                    .values()
                    .position(|visited_light| *visited_light == **potential_light)
                    .is_none()
            })
            .map(|light| {
                let connected = lights_to_connections.get(light).unwrap();
                let cons_not_visited = connected
                    .iter()
                    .filter(|c| coords.values().position(|ll| *ll == **c).is_none())
                    .count();
                match cons_not_visited {
                    1..=2 => (*light, cons_not_visited == 1),
                    _ => panic!("{cons_not_visited} ({connected:?})"),
                }
            })
            .next()
        {
            Some((next, is_corner)) => {
                println!("i ({x}|{y})");
                coords.insert((x, y), next_light);
                if is_corner {
                    y += 1;
                    rev = !rev;
                } else {
                    if rev {
                        x -= 1;
                    } else {
                        x += 1;
                    }
                }
                next_light = next;
            }
            None => break,
        }
    }

    println!("{coords:?}");

    let max_x = coords.keys().map(|(x, _y)| *x).max().unwrap();
    let max_y = coords.keys().map(|(_x, y)| *y).max().unwrap();

    println!("{max_x} x {max_y}");

    Ok(())
}

fn is_visited(potential_light: usize, coords: &HashMap<(usize, usize), usize>) -> bool {
    coords
        .values()
        .position(|visited_light| *visited_light == potential_light)
        .is_some()
}

fn input_to_light_connections(content: String) -> HashMap<usize, HashSet<usize>> {
    let mut wires: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in content.lines() {
        let mut split = line.split('-');
        let a = split.next().unwrap().parse().unwrap();
        let bs: Vec<usize> = split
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

fn link(wires: &mut HashMap<usize, HashSet<usize>>, a: usize, b: usize) {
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
