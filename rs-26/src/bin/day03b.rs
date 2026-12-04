use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day03.txt")?;

    let mazes: Vec<String> = content.split("---").map(|s| s.trim().to_string()).collect();
    for maze in mazes {
        let coords: Vec<Vec<char>> = maze.lines().map(|l| l.chars().collect()).collect();

        let mut squares = 0;
        for y in 0..coords.len() {
            let row = &coords[y];
            for x in 0..row.len() {
                let tile = row[x];
                // found a tree
                if tile == '#' {
                    // check for other trees in the remaining map
                    for dy in 0..(coords.len() - y) {
                        for dx in 1..(row.len() - x) {
                            if let Some('#') = get(&coords, x + dx, y + dy) {
                                // found one, now use the same distances to directly check for other trees
                                if dy > x {
                                    // negative coordinates now allowed
                                    continue;
                                }
                                if let Some('#') = get(&coords, x - dy, y + dx)
                                    && let Some('#') = get(&coords, x - dy + dx, y + dx + dy)
                                {
                                    // that's a square
                                    squares += 1;
                                }
                            };
                        }
                    }
                }
            }
        }
        println!("{squares}");
    }

    Ok(())
}

fn get(coords: &[Vec<char>], x: usize, y: usize) -> Option<char> {
    coords.get(y)?.get(x).map(|c| *c)
}
