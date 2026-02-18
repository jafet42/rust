use super::*;

/// `std::fmt::Display` is the trait used by the Rust standard library
/// for formatting data types into strings to be displayed to users.
/// This module implements this trait for our Datalog syntax types:
///   `Program`, `Rule`, `Atom<VarOrCon>`, and so on.
use std::fmt;

/// This type gives a convenient way to display a sequence of displayable elements,
/// where each element is separated by displaying a separator string.
/// For example, displaying numbers [1,2,3_u32] with separator "," gives "1,2,3".
pub struct Separated<'a, T, I: IntoIterator<Item = T>> {
    pub separator: &'a str,
    pub iterator: I,
}

/// Tell Rust how to display a separated structure, whenever
/// the iterated element type `T` can be formatted.
///
/// Because `std::fmt::Display::fmt` takes a `&self` reference,
/// we cannot iterate over `self.iterator` directly, because this
/// would mutate it (requiring &mut self).
/// So this block requires `I: Clone`! We can consume a
/// clone of `self.iterator` without changing `self.iterator` itself!
impl<T, I> fmt::Display for Separated<'_, T, I>
where
    T: fmt::Display,
    I: Clone + IntoIterator<Item = T>,
{
    /// Tell Rust how to format this `Separated` value.
    /// The idea is that you interleave the formatting of
    /// iterated values (using `T::fmt`) and the separator (using `str::fmt`).
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut it = self.iterator.clone().into_iter();
        if let Some(first) = it.next() {
            write!(f, "{first}")?;
            for item in it {
                write!(f, "{}{}", self.separator, item)?;
            }
        }
        Ok(())
    }
}

/// This trait gives the `separate` method, which
/// transforms a `Self` value into a `Separate<T, Self>` value.
pub trait Separate<'a, T>
where
    Self: Clone + IntoIterator<Item = T>,
{
    fn separate(self, separator: &'a str) -> Separated<'a, T, Self> {
        // Because this trait is so simple,
        // we can give a default implementation here already,
        // even though we are dealing with abstract types `T` and `Self`.
        Separated {
            separator,
            iterator: self,
        }
    }
}

/// Give a blanket implementation of the `Separate<T>` trait
/// to everything already with the `Iterator<T>` trait!
/// For example, now `[1,2,3_u32].iter()` has the `separate` method!
impl<'a, T, I: Clone + IntoIterator<Item = T>> Separate<'a, T> for I {
    // No more is needed here, because the only trait method
    // is `separate`, which has a default implementation (above).
}

impl fmt::Display for ConSymb {
    /// Tell Rust how to display constants, for example in `print!("{c}")` with constant `c`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for VarSymb {
    /// Tell Rust how to display variables, for example in `print!("{v}")` with variable `v`.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for VarOrCon {
    /// Tell Rust how to display a `VarOrCon`.
    // Tip: implement and use `fmt::Display` for VarSymb and ConSymb.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            VarOrCon::Var(v) => write!(f, "{v}"),
            VarOrCon::Con(c) => write!(f, "{c}"),
        }
    }
}

impl<T: fmt::Display> fmt::Display for Atom<T> {
    /// Tell Rust how to display a `Atom<T>`. whenever `T` already
    /// implements `fmt::Display`.
    // Tip: implement and use `fmt::Display` for VarOrCon and ConSymb.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.pred)?;
        if !self.args.is_empty() {
            write!(f, "({})", self.args.iter().separate(", "))?;
        }
        Ok(())
    }
}
impl fmt::Display for Rule {
    /// Tell Rust how to display a `Rule`
    // Tip: implement and use `fmt::Display` for Atom<VarOrCon>.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.head)?;
        if !self.body.is_empty() {
            write!(f, " :- {}", self.body.iter().separate(", "))?;
        }
        Ok(())
    }
}

impl fmt::Display for Program {
    /// Tell Rust how to display a `Rule`
    // Tip: implement and use `fmt::Display` for Atom<VarOrCon>.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.rules.iter().separate(".\n"))
    }
}

#[cfg(test)]
mod test {
    use crate::test_utils::*;

    #[test]
    fn format_catom_0() {
        for (ca, expected) in [
            (catom("p", []), "p"),
            (catom("foo", []), "foo"),
            (catom("foo", ["zig"]), "foo(zig)"),
            // TODO
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_catom_1() {
        for (ca, expected) in [
            (catom("binkus", ["zorp", "zango"]), "binkus(zorp, zango)"),
            (catom("zWAH", ["z5667788", "qq"]), "zWAH(z5667788, qq)"),
            // TODO
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_vatom_0() {
        for (ca, expected) in [
            (vatom("p", []), "p"),
            (vatom("foo", []), "foo"),
            (vatom("foo", [c("zig")]), "foo(zig)"),
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_vatom_1() {
        for (ca, expected) in [
            (vatom("binkus", [c("zorp"), v("Q")]), "binkus(zorp, Q)"),
            (vatom("tt", [c("tt7"), c("qq"), v("W8")]), "tt(tt7, qq, W8)"),
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_rule_0() {
        for (ca, expected) in [
            (rule(vatom("t", []), []), "t"),
            (rule(vatom("t", [v("Q"), c("h")]), []), "t(Q, h)"),
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_rule_1() {
        for (ca, expected) in [
            (rule(vatom("t", []), [vatom("qqq", [])]), "t :- qqq"),
            (
                rule(vatom("t", []), [vatom("qqq", []), vatom("boop", [])]),
                "t :- qqq, boop",
            ),
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }

    #[test]
    fn format_rule_2() {
        for (ca, expected) in [
            (
                rule(
                    vatom("t", []),
                    [vatom("f", [v("X"), v("Q")]), vatom("boop", [])],
                ),
                "t :- f(X, Q), boop",
            ),
            (
                rule(
                    vatom("t", [v("R"), c("whee99")]),
                    [vatom("f", [v("X"), v("Q")]), vatom("q", [c("t88")])],
                ),
                "t(R, whee99) :- f(X, Q), q(t88)",
            ),
        ] {
            assert_eq!(expected, &format!("{ca}"))
        }
    }
}
