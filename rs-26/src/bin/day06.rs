use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day06.txt")?;

    let mut lights_to_connections = input_to_light_connections(content);
    // println!("{lights_to_connections:?}");

    // algo:
    // - find corner
    // - move along border
    // - remove outer lights
    // - repeat; last tile should be mid
    loop {
        let corner_light = lights_to_connections
            .iter()
            .find(|(_k, v)| v.len() == 2)
            .map(|(k, _v)| *k)
            .unwrap();

        let mut unlinked = HashSet::new();
        let mut adjacent = mark_unlinked(&lights_to_connections, corner_light, &mut unlinked);
        let mut next_run = Vec::new();
        while !adjacent.is_empty() {
            next_run.clear();
            for adjacent_light in &adjacent {
                let connected_to = lights_to_connections.get(adjacent_light).unwrap();
                if connected_to.len() > 3 {
                    // inner light, stop
                    continue;
                }
                if unlinked.contains(adjacent_light) {
                    // virtually gone, stop
                    continue;
                }
                for a in mark_unlinked(&mut lights_to_connections, *adjacent_light, &mut unlinked) {
                    next_run.push(a);
                }
            }
            adjacent.clear();
            for l in &next_run {
                adjacent.insert(*l);
            }
        }
        unlink(&mut lights_to_connections, &unlinked);

        // println!("{lights_to_connections:?}");
        if lights_to_connections.len() == 1 {
            break;
        }
    }

    println!("{}", lights_to_connections.keys().next().unwrap());

    Ok(())
}

fn unlink(lights_to_connections: &mut HashMap<usize, HashSet<usize>>, unlinked: &HashSet<usize>) {
    for to_unlink in unlinked.iter() {
        // remove light
        if let Some(others) = lights_to_connections.remove(to_unlink) {
            // remove link to removed light in other lights
            for o in others {
                lights_to_connections.entry(o).and_modify(|cons| {
                    cons.remove(to_unlink);
                });
            }
        }
    }
}

fn mark_unlinked(
    lights_to_connections: &HashMap<usize, HashSet<usize>>,
    light: usize,
    unlinked: &mut HashSet<usize>,
) -> HashSet<usize> {
    // check light
    if let Some(other_lights) = lights_to_connections.get(&light) {
        unlinked.insert(light);
        // return connected lights
        return other_lights.clone();
    }
    return HashSet::new();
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
