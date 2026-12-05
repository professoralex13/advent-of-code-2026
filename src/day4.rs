pub fn min_instruction_length(input: &str) -> usize {
    min_instruction(input).len()
}

pub fn min_instruction(input: &str) -> Vec<char> {
    let characters = input.chars().collect::<Vec<_>>();

    // Could be optimized slightly further by trimming wildcards from the end, they do not change the result
    // Wildcards can also be trimmed from the start, however this causes a right shift by the number of trimmed wildcards

    if characters.len() == 0 {
        return vec!['?'];
    }

    let mut min_len = 1;

    'outer: while min_len <= characters.len() {
        let mut current_inner = characters[..min_len].to_vec();

        'inner: for (i, entry) in characters.iter().enumerate() {
            if *entry == '?' {
                continue 'inner;
            }

            if current_inner[i % min_len] == '?' || current_inner[i % min_len] == *entry {
                current_inner[i % min_len] = *entry;
            } else {
                min_len += 1;

                continue 'outer;
            }
        }

        return current_inner;
    }

    return characters;
}

#[cfg(test)]
mod test {
    use crate::day4::min_instruction_length;

    #[test]
    fn test1() {
        let input = "o??v???y";

        assert_eq!(min_instruction_length(input), 5);
    }

    #[test]
    fn test2() {
        let input = "??bg?v??";

        assert_eq!(min_instruction_length(input), 4);
    }

    #[test]
    fn test3() {
        let input = "??b?????";

        assert_eq!(min_instruction_length(input), 1);
    }

    #[test]
    fn test4() {
        let input = "???";

        assert_eq!(min_instruction_length(input), 1);
    }

    #[test]
    fn test5() {
        let input = "rgbrgbrgbr";

        assert_eq!(min_instruction_length(input), 3);
    }

    #[test]
    fn test6() {
        let input = "?rv";

        assert_eq!(min_instruction_length(input), 2);
    }

    #[test]
    fn test7() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

        assert_eq!(min_instruction_length(input), 16);
    }
}
