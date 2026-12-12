use logging_timer::time;

#[time]
pub fn find_password_slow(seed: &str, start: usize, len: usize) -> String {
    let mut string = seed.to_string();

    let mut i = 0;
    while string.len() < len + start {
        let addition = string[i..i * 2 + 1].chars().rev().collect::<Vec<_>>();

        string.extend(addition);

        i += 1;
    }

    string[start - 1..start + len - 1].to_string()
}

#[time]
pub fn find_password_fast(seed: &str, start: usize, len: usize) -> String {
    let start = start - 1; // Question uses 1-indexing

    String::from_iter((start..start + len).map(|i| {
        let mut index = i;

        while index >= seed.len() {
            let offset = index - seed.len();

            let section = ((1 + 8 * offset).isqrt() - 1) / 2;

            let section_pos = ((section + 1).pow(2) + (section + 1)) / 2 - offset - 1;

            index = section + section_pos;
        }

        seed.chars().nth(index).unwrap()
    }))
}
