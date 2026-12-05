use std::collections::HashMap;

pub fn multiply_n(ids: Vec<i32>, mut n: usize, most: bool) -> i32 {
    if n == 0 {
        return 0;
    }

    let mut occurances = HashMap::new();

    for id in ids {
        *occurances.entry(id).or_insert(0) += 1;
    }

    let mut ordered_occurances: Vec<_> = occurances.into_iter().collect();

    n = n.min(ordered_occurances.len());

    let sort_fn = |&(key, val): &(i32, i32)| ((if most { -val } else { val }), key);

    // AI suggested this after my first correct answer, only ensures the nth - 1 entry is in the correct position, which is all that is needed for this question
    // ordered_occurances.select_nth_unstable_by_key(n - 1, sort_fn);

    // My original solution used this instead of the above, this is O(n * log(n)), as opposed to O(n) above
    ordered_occurances.sort_unstable_by_key(sort_fn);

    ordered_occurances[..n]
        .into_iter()
        .map(|(key, _)| key)
        .product()
}

#[cfg(test)]
mod test {
    use crate::day1::multiply_n;

    fn input() -> Vec<i32> {
        vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ]
    }

    #[test]
    fn test_most_common() {
        assert_eq!(multiply_n(input(), 3, true), 186276);
    }

    #[test]
    fn test_least_common() {
        assert_eq!(multiply_n(input(), 3, false), 193050);
    }

    #[test]
    fn range_test() {
        let input = vec![1, 1, 1, 2, 2, 3];

        assert_eq!(multiply_n(input.clone(), 4, true), 6);
        assert_eq!(multiply_n(input.clone(), 3, true), 6);
        assert_eq!(multiply_n(input, 2, true), 2);
    }

    #[test]
    fn tie_break() {
        let input = vec![1, 1, 2, 2, 3, 3];

        assert_eq!(multiply_n(input, 2, true), 2);
    }
}
