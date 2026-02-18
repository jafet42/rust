use indexmap::IndexSet;

// Tip: see the unit tests for detailed positive and negative
//      example input-output pairs!

/// Return the largest integer in the given list.
/// Return `None` if and only if the input is empty.
pub fn largest(list: &[u32]) -> Option<u32> {
    list.iter().copied().max()
}

/// Given a vector of N `u16`-pairs, return a vector of `u16`s, whese
/// each Nth output is the largest number in the Nth input.
pub fn smallest_in_each(pairs: &[(u16, u16)]) -> Vec<u16> {
    pairs.iter().map(|(x, y)| (*x).min(*y)).collect()
}

/// Given the follow (singleton) error-value type...
#[derive(Copy, Clone, Debug)]
pub enum SumError {
    CannotFitInU8,
}
/// ... Return the sum of all unsigned bytes in the given list, but
/// returning an error if the sum would overflow the capacity of `u8`.
pub fn add_without_overflow(list: &[u8]) -> Result<u8, SumError> {
    let mut total = 0u8;
    for x in list {
        total = total.checked_add(*x).ok_or(SumError::CannotFitInU8)?;
    }
    Ok(total)
}

/// Given three iterators, return a new iterator whose Nth value is
/// triple [x,y,z] if the input iterators' Nth values are x, y, and z, respectively.
// Tip: Iterators are really everywhere in Rust, so get familiar with the
//      (super useful) iterator adaptors and transformers available.
//      The standard library has everything you need at
//      https://doc.rust-lang.org/std/iter/trait.Iterator.html.
pub fn zip_three<I>(a: I, b: I, c: I) -> impl Iterator<Item = [char; 3]>
where
    I: IntoIterator<Item = char>,
{
    a.into_iter()
        .zip(b)
        .zip(c)
        .map(|((x, y), z)| [x, y, z])
}

/// Reverse the numbers in the given iterator.
// Tip: The input is passed by value. You can consume / mutate it.
pub fn reverse(numbers: impl Iterator<Item = u32>) -> impl Iterator<Item = u32> {
    let mut v: Vec<_> = numbers.collect();
    v.reverse();
    v.into_iter()
}

/// Call `visit(X)` for each X where
/// - X is a subset of `items`, and
/// - the number of items in X is exactly `per_visit`.
// Tip: This one is tricky! Maybe try one of the following approaches:
//      - write a recursive function, at each depth considering whether/not to include one item.
//        (maybe your approach to the Python Knapsack puzzle can help here?)
//      - figure out how to use https://docs.rs/itertools/0.14.0/itertools/trait.Itertools.html#method.multi_cartesian_product
//        to your advantage
// Tip: Knowing how to solve this will help you with the main assignment for sure!
pub fn visit_products(
    per_visit: usize,
    items: &IndexSet<char>,
    visit: &mut impl FnMut(&IndexSet<char>),
) {
    fn rec(
        per_visit: usize,
        items: &[char],
        idx: usize,
        curr: &mut IndexSet<char>,
        visit: &mut impl FnMut(&IndexSet<char>),
    ) {
        if curr.len() == per_visit {
            visit(curr);
            return;
        }
        if idx >= items.len() {
            return;
        }
        if curr.len() + (items.len() - idx) < per_visit {
            return;
        }

        curr.insert(items[idx]);
        rec(per_visit, items, idx + 1, curr, visit);
        curr.shift_remove(&items[idx]);

        rec(per_visit, items, idx + 1, curr, visit);
    }

    let vec: Vec<_> = items.iter().copied().collect();
    rec(per_visit, &vec, 0, &mut Default::default(), visit)
}

/// Given a range of bytes ..N representing {0, 1, 2, 3, ..., N-1},
/// visit ALL subsets of these numbers.
pub fn visit_subsets(range: std::ops::RangeTo<u8>, visit: &mut impl FnMut(&IndexSet<u8>)) {
    fn visit_subsets_rec(
        range: std::ops::RangeTo<u8>,
        set: &mut IndexSet<u8>,
        visit: &mut impl FnMut(&IndexSet<u8>),
    ) {
        fn rec(
            i: u8,
            end: u8,
            set: &mut IndexSet<u8>,
            visit: &mut impl FnMut(&IndexSet<u8>),
        ) {
            if i == end {
                visit(set);
                return;
            }

            rec(i + 1, end, set, visit);
            set.insert(i);
            rec(i + 1, end, set, visit);
            set.shift_remove(&i);
        }

        rec(0, range.end, set, visit);
    }
    visit_subsets_rec(range, &mut Default::default(), visit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    /// Check that the empty array has no largest u32
    fn largest_0() {
        assert_eq!(None, largest(&[]))
    }

    #[test]
    fn largest_1() {
        assert_eq!(Some(9), largest(&[1, 9, 5, 2]))
    }

    #[test]
    /// Can your `largest` handle repeated values?
    fn largest_2() {
        assert_eq!(Some(200), largest(&[199, 200, 199, 0, 0, 23]))
    }

    #[test]
    /// Can your `largest` handle longer arrays?
    fn largest_3() {
        assert_eq!(Some(77), largest((1..=77).collect::<Vec<_>>().as_slice()))
    }

    #[test]
    fn largest_4() {
        assert_eq!(
            Some(50),
            largest((10..=50).rev().collect::<Vec<_>>().as_slice())
        )
    }

    #[test]
    /// Can your `smallest_in_each` handle an empty array?
    fn smallest_in_each_0() {
        assert!(smallest_in_each(&[]).is_empty())
    }

    #[test]
    /// Does your `smallest_in_each` handle this singleton case correctly?
    fn smallest_in_each_1() {
        assert_eq!(vec![4], smallest_in_each(&[(6, 4)]))
    }

    #[test]
    /// Does your `smallest_in_each` handle this 3-array correctly?
    fn smallest_in_each_2() {
        assert_eq!(
            vec![4, 0, 31],
            smallest_in_each(&[(4, 5), (0, 0), (31, 99)])
        )
    }

    #[test]
    /// Is your `smallest_in_each` always the right length?
    fn smallest_in_each_3() {
        for start in 0..5 {
            for end in 5..9 {
                assert_eq!(
                    (start..end).len(),
                    smallest_in_each(
                        (start..end)
                            .into_iter()
                            .map(|x| (x, x))
                            .collect::<Vec<_>>()
                            .as_slice()
                    )
                    .len()
                )
            }
        }
    }

    #[test]
    /// Does your `add_without_overflow` handle an empty input?
    fn add_without_overflow_1() {
        assert_eq!(Some(0), add_without_overflow(&[]).ok())
    }

    #[test]
    /// Does your `add_without_overflow` handle a single byte?
    fn add_without_overflow_2() {
        for byte in [0u8, 33, 22, 200] {
            assert_eq!(Some(byte), add_without_overflow(&[byte]).ok())
        }
    }

    #[test]
    /// Does your `add_without_overflow` handle an array that DOES fit in a byte?
    fn add_without_overflow_3() {
        assert_eq!(
            Some(0 + 33 + 22 + 93 + 2),
            add_without_overflow(&[0, 33, 22, 93, 2]).ok()
        )
    }

    #[test]
    /// Does your `add_without_overflow` detect overflow?
    fn add_without_overflow_4() {
        assert!(add_without_overflow(&[200, 200]).is_err());
        assert!(add_without_overflow(&[40, 40, 40, 40, 100]).is_err());
        assert!(add_without_overflow(&[255, 1]).is_err());
        assert!(add_without_overflow(&[66, 11, 99, 88, 22, 88, 99, 33, 22]).is_err());
    }

    #[test]
    /// Does your `zip_three` return nothing when one input is empty?
    fn zip_three_0() {
        assert_eq!(None, zip_three(None, Some('x'), Some('y')).next())
    }

    #[test]
    /// Does your `zip_three` return the expected singleton?
    fn zip_three_1() {
        assert_eq!(
            vec![['b', 'x', 'R']],
            zip_three(['b'], ['x'], ['R']).collect::<Vec<_>>()
        )
    }

    #[test]
    /// Does your `zip_three` return the expected length?
    fn zip_three_2() {
        for end in 0..6 {
            let it = ['x', 'y', 'z', 'A', 'q', '3', 'h', ';'][..end]
                .iter()
                .copied();
            let zipped = zip_three(it.clone(), it.clone(), it.clone());
            assert_eq!(it.count(), zipped.count())
        }
    }

    #[test]
    /// Does your `zip_three` return the expected 2-list?
    fn zip_three_3() {
        assert_eq!(
            vec![['b', 'q', 'R'], ['x', '1', '2']],
            zip_three(['b', 'x'], ['q', '1'], ['R', '2']).collect::<Vec<_>>()
        )
    }

    #[test]
    /// Does your `reverse` handle an empty input?
    fn reverse_0() {
        assert!(reverse(None.into_iter()).next().is_none())
    }

    #[test]
    /// Does your `reverse` handle this array correctly?
    fn reverse_1() {
        assert_eq!(
            vec![9, 1, 2, 4, 6,],
            reverse([6, 4, 2, 1, 9].into_iter()).collect::<Vec<_>>()
        )
    }

    #[test]
    /// Does applying your `reverse` twice recreate each of these arrays?
    fn reverse_2() {
        let all: &[&[u32]] = &[&[0, 1, 2], &[3, 4, 5, 7, 9, 3], &[], &[4]];
        for nums in all {
            assert_eq!(
                nums.into_iter().copied().collect::<Vec<_>>(),
                reverse(reverse(nums.into_iter().copied())).collect::<Vec<_>>()
            )
        }
    }

    // A utility function for the following tests
    fn as_sorted_vec<T: Ord + Clone>(set: &IndexSet<T>) -> Vec<T> {
        let mut vec: Vec<_> = set.iter().cloned().collect();
        vec.sort();
        vec.dedup();
        vec
    }

    #[test]
    fn visit_products_0() {
        // The hardcoded test inputs
        type Hardcoded = &'static [&'static [char]];

        // A type which we can convert Hardcoded AND the test output into (for comparison)
        type Visited = IndexSet<Vec<char>>;

        fn convert(r: Hardcoded) -> Visited {
            r.iter().copied().map(<[char]>::to_vec).collect()
        }

        // Run given test input and convert output
        fn reality(per_visit: usize, items: &IndexSet<char>) -> Visited {
            let mut visited: Visited = Default::default();
            visit_products(per_visit, &items, &mut |set: &IndexSet<char>| {
                assert!(set.is_subset(&items));
                visited.insert(as_sorted_vec(set));
            });
            visited
        }

        // Several test cases...

        let items = &['x', 'y'].into_iter().collect();
        let expectation = convert(&[&[]]);
        assert_eq!(expectation, reality(0, &items));

        let items = &['x', 'y'].into_iter().collect();
        let expectation = convert(&[&['x'], &['y']]);
        assert_eq!(expectation, reality(1, &items));

        let items = &['w', 'x', 'y', 'z'].into_iter().collect();
        let expectation = convert(&[&['w'], &['x'], &['y'], &['z']]);
        assert_eq!(expectation, reality(1, &items));

        let items = &['x', 'y', 'z'].into_iter().collect();
        let expectation = convert(&[&['x', 'y'], &['y', 'z'], &['x', 'z']]);
        assert_eq!(expectation, reality(2, &items));

        let items = &['w', 'x', 'y', 'z'].into_iter().collect();
        let expectation = convert(&[
            &['x', 'y', 'z'],
            &['w', 'y', 'z'],
            &['w', 'x', 'z'],
            &['w', 'x', 'y'],
        ]);
        assert_eq!(expectation, reality(3, &items));

        let items = &['w', 'x', 'y', 'z'].into_iter().collect();
        let expectation = convert(&[&['w', 'x', 'y', 'z']]);
        assert_eq!(expectation, reality(4, &items));
    }

    #[test]
    fn visit_each_subset_0() {
        type Raw = &'static [&'static [u8]];
        type Visited = IndexSet<Vec<u8>>;
        fn convert(r: Raw) -> Visited {
            r.iter().copied().map(<[u8]>::to_vec).collect()
        }

        fn reality(range: std::ops::RangeTo<u8>) -> Visited {
            let mut visited: Visited = Default::default();
            visit_subsets(range, &mut |set: &IndexSet<u8>| {
                for i in set {
                    assert!(range.contains(i));
                }
                visited.insert(as_sorted_vec(set));
            });
            visited
        }

        let expectation: Visited = convert(&[&[]]);
        assert_eq!(expectation, reality(..0));

        let expectation: Visited = convert(&[&[], &[0]]);
        assert_eq!(expectation, reality(..1));

        let expectation: Visited = convert(&[&[], &[0], &[1], &[0, 1]]);
        assert_eq!(expectation, reality(..2));

        let expectation: Visited =
            convert(&[&[], &[0], &[1], &[0, 1], &[2], &[0, 2], &[1, 2], &[0, 1, 2]]);
        assert_eq!(expectation, reality(..3));

        let expectation: Visited = convert(&[
            &[],
            &[0],
            &[1],
            &[0, 1],
            &[2],
            &[0, 2],
            &[1, 2],
            &[0, 1, 2],
            &[3],
            &[0, 3],
            &[1, 3],
            &[2, 3],
            &[0, 1, 3],
            &[0, 2, 3],
            &[1, 2, 3],
            &[0, 1, 2, 3],
        ]);
        assert_eq!(expectation, reality(..4));
    }
}
