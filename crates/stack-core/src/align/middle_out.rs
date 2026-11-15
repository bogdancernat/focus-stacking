//! The order frames are aligned in: from the reference in the middle of the stack outward.

use std::cmp::Ordering;

/// The index of the reference frame: the middle one, which keeps the largest
/// misalignment to it, at either end of the stack, as small as possible.
pub(crate) fn reference_index(frame_count: usize) -> usize {
    frame_count / 2
}

/// Frame indices from the reference outward: the reference, the frames after it,
/// then the frames before it, nearest first. Each frame then comes after its
/// neighbour toward the reference.
pub(crate) fn middle_out_order(frame_count: usize) -> Vec<usize> {
    let reference = reference_index(frame_count);
    (reference..frame_count)
        .chain((0..reference).rev())
        .collect()
}

/// The frame next to `index` on the way to `reference`, or `None` for the reference itself.
pub(crate) fn toward_reference(index: usize, reference: usize) -> Option<usize> {
    match index.cmp(&reference) {
        Ordering::Less => Some(index + 1),
        Ordering::Equal => None,
        Ordering::Greater => Some(index - 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_starts_in_the_middle_and_works_outward() {
        assert_eq!(middle_out_order(5), [2, 3, 4, 1, 0]);
        assert_eq!(middle_out_order(4), [2, 3, 1, 0]);
        assert_eq!(middle_out_order(1), [0]);
        assert!(middle_out_order(0).is_empty());
    }

    #[test]
    fn every_frame_comes_after_its_neighbour_toward_the_reference() {
        let order = middle_out_order(7);
        let reference = reference_index(7);
        for (position, &index) in order.iter().enumerate() {
            if let Some(neighbour) = toward_reference(index, reference) {
                assert!(order[..position].contains(&neighbour), "frame {index}");
            }
        }
    }
}
