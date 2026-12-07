use std::fs::File;
use std::collections::{VecDeque, HashMap};
use std::io::{BufRead, BufReader};

fn load_words(filename: &str) -> Vec<String> {
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|line| line.expect("Failed to read line"))
        .filter(|word| word.len() == 5)
        .map(|word| word.to_lowercase())
        .collect()
}

fn is_one_letter_different_2(first: &str, second: &str) -> bool {
    let first_bytes = unsafe {
        std::ptr::read_unaligned(first.as_bytes().as_ptr().cast::<u64>())
    };
    let second_bytes = unsafe {
        std::ptr::read_unaligned(second.as_bytes().as_ptr().cast::<u64>())
    };
    
    // println!("first: {:x} second: {:x}", first_bytes, second_bytes);

    // This mask is restricted to 5 bytes. This avoids any issues with the undefined bytes being read above.
    let mask: u64 = 0x0000f7f7f7f7f7f;
    let msb: u64 = 0x8080808080808080;
    let bits = (((first_bytes ^ second_bytes) & mask) + mask) & msb;

    return bits.count_ones() == 1;
}

// fn is_one_letter_different(first: &str, second: &str) -> bool {
//     let mut diffs = 0;
 
//     for i in 0..first.len() {
//         if first.as_bytes()[i] != second.as_bytes()[i] {
//             diffs += 1;
//         }
//     }

//     return diffs == 1;
// }

fn expand<'a>(current: &str, words: &'a [String]) -> Vec<&'a str> {
    words
        .iter()
        .filter(|word| is_one_letter_different_2(current, word))
        .map(String::as_str)
        .collect()
}

fn main() {
    let words = load_words("/usr/share/dict/words");
    //println!("{}", words.join("\n"));

    let start = "short";
    let end = "bread";


    let mut to_visit = VecDeque::from([start]);
    let mut visited: HashMap<&str, Option<&str>> = HashMap::new();
    visited.insert(start, None);

    while let Some(current) = to_visit.pop_front() {
        if current == end {
            println!("Found path...");
            break;
        }
        let next_words = expand(current, &words);
        // println!("Current: {} Next: {}", current_word, next_words.join(", "));

        for word in next_words.iter() {
            if !visited.contains_key(word) {
                to_visit.push_back(word);
                visited.insert(word, Some(current));
            }
        }
    }

    if visited.contains_key(end) {
        let mut path = vec!(end);
        let mut current = end;
        loop {


            match visited.get(current).expect("Missing path entry") {
                Some(parent) => {
                    current = parent;
                    path.push(current);
                },
                None => break,
            }
        }    

        path.reverse();
        print!("Full path: {}", path.join(" => "));
    }

    // println!("Test short, short: {}", is_one_letter_different_2("short", "short"));
    // println!("Test short, shirt: {}", is_one_letter_different_2("short", "shirt"));
    // println!("Test chips, ships: {}", is_one_letter_different_2("chips", "ships"));
    // println!("Test chirs, ships: {}", is_one_letter_different_2("chirs", "ships"));
}
