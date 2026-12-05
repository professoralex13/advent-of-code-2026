pub fn index_to_char(input: usize) -> char {
    match input {
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        x => panic!("unknown input {x}"),
    }
}

fn char_to_index(input: char) -> usize {
    match input {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        x => panic!("unknown input {x}"),
    }
}

fn offset_between(a: char, b: char) -> usize {
    ((char_to_index(b) as i32 - char_to_index(a) as i32 - 1).rem_euclid(6) + 1) as usize
}

/// O(n) time
pub fn distance_travelled(commands: Vec<char>) -> usize {
    let mut sum = char_to_index(commands[0]);

    if sum == 0 {
        sum += 6;
    }

    for [prev, curr] in commands.array_windows() {
        sum += offset_between(*prev, *curr);
    }

    sum
}

/// O(n * log(n)) time
pub fn max_distance_travelled_slow(mut commands: Vec<char>) -> usize {
    commands.sort_unstable_by_key(|char| {
        if *char == 'r' {
            0
        } else {
            7 - char_to_index(*char)
        }
    });

    distance_travelled(commands)
}

/// O(n) time
pub fn max_distance_travelled(commands: Vec<char>) -> usize {
    let mut counts = [0; 6];

    // Handles the starting at r
    counts[0] = 1;

    // Count number of occurances
    for input in commands {
        counts[char_to_index(input)] += 1;
    }

    // Attach the original index with enumerate(), then reverse all but the 'r' count
    let mut existing = counts.into_iter().enumerate().collect::<Vec<_>>();
    existing[1..].reverse();

    // Remove any empty counts
    let remaining = existing
        .into_iter()
        .filter(|(_, count)| *count != 0)
        .collect::<Vec<_>>();

    let mut sum = 0;

    // Sum is the number of repetitions of a character,
    for (_, count) in &remaining {
        sum += (count - 1) * 6;
    }

    // plus the offset between adjacent chars
    for &[(a, _), (b, _)] in remaining.array_windows() {
        sum += offset_between(index_to_char(a), index_to_char(b))
    }

    sum
}
