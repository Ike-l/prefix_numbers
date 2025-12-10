#[allow(unused_imports)]
use crate::{
    exhaustive_ver::exhaustive_test,
    radix_ver::radix_test
};

pub mod exhaustive_ver;
pub mod radix_ver;

pub fn largest_prefix(first_array: &[u32], second_array: &[u32]) -> u32 {
    radix_test(first_array, second_array)
}

#[cfg(test)]
mod tests {
    use crate::largest_prefix;

    #[test]
    fn empty_inputs() {
        let a: [u32; 0] = [];
        let b: [u32; 0] = [];
        assert_eq!(largest_prefix(&a, &b), 0);
    }

    #[test]
    fn one_empty() {
        let a = [1234];
        let b: [u32; 0] = [];
        assert_eq!(largest_prefix(&a, &b), 0);

        let a: [u32; 0] = [];
        let b = [5678];
        assert_eq!(largest_prefix(&a, &b), 0);
    }

    #[test]
    fn no_common_prefix() {
        let a = [1234];
        let b = [9876];
        assert_eq!(largest_prefix(&a, &b), 0);
    }

    #[test]
    fn full_match() {
        let a = [1234];
        let b = [1234];
        assert_eq!(largest_prefix(&a, &b), 4);
    }

    #[test]
    fn partial_match() {
        let a = [431];
        let b = [4391];
        assert_eq!(largest_prefix(&a, &b), 2);
    }

    #[test]
    fn multiple_entries() {
        let a = [1, 2, 32, 431];
        let b = [9, 89, 34, 4391];
        assert_eq!(largest_prefix(&a, &b), 2);
    }

    #[test]
    fn multiple_candidates() {
        let a = [1239, 5678, 12004];
        let b = [1234, 5600, 12999];
        assert_eq!(largest_prefix(&a, &b), 3);
    }

    use proptest::prelude::*;

    fn digits(n: u32) -> u32 {
        n.to_string().len() as u32
    }

    proptest! {
        #[test]
        fn prefix_never_exceeds_digit_bounds(x in any::<u32>(), y in any::<u32>()) {
            let out = largest_prefix(&[x], &[y]);
            let d = digits(x).min(digits(y));
            prop_assert!(out <= d);
        }

        #[test]
        fn symmetry(
            data in proptest::collection::vec((any::<u32>(), any::<u32>()), 0..50)
        ) {
            let (xs, ys): (Vec<_>, Vec<_>) = data.into_iter().unzip();
            let a = largest_prefix(&xs, &ys);
            let b = largest_prefix(&ys, &xs);
            prop_assert_eq!(a, b);
        }

        #[test]
        fn deterministic(xs in proptest::collection::vec(any::<u32>(), 0..50),
                        ys in proptest::collection::vec(any::<u32>(), 0..50)) {
            let a = largest_prefix(&xs, &ys);
            let b = largest_prefix(&xs, &ys);
            prop_assert_eq!(a, b);
        }

        #[test]
        fn suffix_extension_does_not_change_prefix(
            x in 0u32..=u32::MAX/10,
            y in 0u32..=u32::MAX/10,
            suffix in 0u32..9
        ) {
            let before = largest_prefix(&[x], &[y]);
            let x_ext = x * 10 + suffix;
            let y_ext = y * 10 + suffix;
            let after = largest_prefix(&[x_ext], &[y_ext]);

            prop_assert_eq!(before, after);
        }

        #[test]
        fn full_match_equals_digit_count(x in any::<u32>()) {
            let out = largest_prefix(&[x], &[x]);
            println!("X: {x:?}");
            prop_assert_eq!(out, digits(x));
        }
    }
}