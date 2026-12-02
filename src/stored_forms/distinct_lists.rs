//! Detect repeated entries without changing their order.

use std::{collections::HashSet, hash::Hash};

/// The first of `items` that repeats one before it, found in one pass with a set of those seen,
/// so that checking a long list a peer sent costs no more than reading it.
pub(crate) fn first_repeat<T: Eq + Hash>(items: &[T]) -> Option<&T> {
    let mut seen = HashSet::with_capacity(items.len());
    items.iter().find(|item| !seen.insert(*item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_item_to_repeat_one_before_it_is_found() {
        assert_eq!(first_repeat(&[3, 1, 4, 1, 5, 3]), Some(&1));
        assert_eq!(first_repeat(&[2, 7, 1, 8]), None);
        assert_eq!(first_repeat::<u8>(&[]), None);
    }
}
