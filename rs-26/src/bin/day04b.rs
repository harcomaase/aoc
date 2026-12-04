use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string("inputs/day04.txt")?;

    let line: String = content.lines().collect();

    // this time we will check whether a growing prefix can potentially repeat
    for i in 1..(line.len() / 2) {
        let slice = &line[0..i];
        let slice_chars: Vec<char> = slice.chars().collect();
        if check_repetition_with_question_marks(&line, &slice_chars) {
            println!("{i}");
            break;
        }
    }

    Ok(())
}

fn check_repetition_with_question_marks(line: &str, slice: &[char]) -> bool {
    let slice_len = slice.len();
    if slice_len == 0 {
        return false;
    }
    let mut pos_to_option: HashMap<usize, char> = HashMap::new();
    // the slice contains questions marks, and we have to check what colours are possible per
    // question mark, to conclude whether we have a repetition or not
    for (i, cc) in line.chars().enumerate() {
        let si = i % slice_len;
        let sc = slice[si];
        // in case of no wildcard, the colours have to match
        if cc != '?' && sc != '?' && cc != sc {
            return false;
        }
        // slice contains question mark, and line does not; now we know which colour the wildcard of
        // the slice has to be, and can store that for later comparison
        if sc == '?' && cc != '?' {
            match pos_to_option.get(&si) {
                Some(opt) => {
                    // option for question mark equals actual value?
                    if cc != *opt {
                        return false;
                    }
                }
                None => {
                    pos_to_option.insert(si, cc);
                }
            };
        }
    }
    true
}
