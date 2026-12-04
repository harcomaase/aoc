use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day04.txt")?;

    let colours = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut barcode = Vec::new();
    let mut instruction_count = 0;

    for line in content.lines() {
        // in case the line contains wildcards, collect given colours of line first
        let line_colours: Vec<String> = colours
            .iter()
            .filter(|c| line.contains(**c))
            .map(|c| c.to_string()) // store as string for later replacement
            .collect();
        if line_colours.is_empty() {
            // only question marks, can be short circuited to 1
            instruction_count += 1;
            continue;
        }
        // now build the possible variants of the line
        let line_variants = build_line_variants(line, line_colours);
        // check each variant, take the lowest repetition value
        let min_instruction_count = line_variants
            .into_iter()
            .map(|line_variant| {
                barcode.clear();
                for c in line_variant.chars() {
                    // check for repetition
                    barcode.push(c);
                    if check_repetition(&line_variant, &barcode) {
                        return barcode.len();
                    }
                }
                panic!("!! unable to find repetition for {line_variant}");
            })
            .min()
            .unwrap();
        instruction_count += min_instruction_count;
    }

    println!("{instruction_count}");

    Ok(())
}

fn build_line_variants(line: &str, line_colours: Vec<String>) -> Vec<String> {
    let mut variants = Vec::new();
    let qm_count = line.chars().filter(|c| *c == '?').count();
    if qm_count == 0 {
        variants.push(line.to_string());
        return variants;
    }
    // will now produce (number of question marks).pow(line_colours.len()) variants
    build_line_variantes_rec(qm_count, line, &line_colours, &mut variants);
    for colour in &line_colours {
        let variant = line.replacen('?', colour, 1);
        variants.push(variant);
    }
    variants
}

fn build_line_variantes_rec(
    qm_count: usize,
    line: &str,
    line_colours: &[String],
    variants: &mut Vec<String>,
) {
    for colour in line_colours {
        let variant = line.replacen('?', colour, 1);
        if qm_count > 1 {
            // replace other question marks
            build_line_variantes_rec(qm_count - 1, &variant, line_colours, variants);
        } else {
            variants.push(variant);
        }
    }
}

fn check_repetition(line: &str, barcode: &[char]) -> bool {
    let barcode_len = barcode.len();
    if barcode_len == 0 {
        return false;
    }
    for (i, cc) in line.chars().enumerate() {
        if cc != barcode[i % barcode_len] {
            return false;
        }
    }
    true
}
