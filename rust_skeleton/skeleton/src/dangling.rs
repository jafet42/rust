use super::*;

/// This trait is implemented by any data type that can be
/// checked for dangling variables.
/// We mostly want `Program` to implement it,
/// but it is helpful for `Rule` (etc.) to also implement it!
pub trait DanglingCheck {
    /// Return any dangling variable, if and only if there is one.
    fn dangling(&self) -> Option<&VarSymb>;

    /// Return Err(v) if and only if some variable v is dangling.
    /// Return Ok(()) otherwise, when no variables are dangling.
    fn no_dangling(&self) -> Result<(), &VarSymb> {
        match self.dangling() {
            None => Ok(()),
            Some(var) => Err(var),
        }
    }
}

impl DanglingCheck for Program {
    fn dangling(&self) -> Option<&VarSymb> {
        // Tip: implement and use `Rule::dangling` here!
        self.rules.iter().find_map(DanglingCheck::dangling)
    }
}

impl DanglingCheck for Rule {
    // Tip: you must somehow
    // 1. consider all variables in the body
    // 2. be able to check if a variable is bound in the head
    // Maybe `https://doc.rust-lang.org/std/iter/struct.Filter.html` is useful?
    fn dangling(&self) -> Option<&VarSymb> {
        let body_vars: IndexSet<_> = self.body_vars().collect();
        self.head
            .args
            .iter()
            .filter_map(VarOrCon::as_var)
            .find(|v| !body_vars.contains(v))
    }
}

impl VarOrCon {
    /// Return this as a Variable, only if it is one.
    // *Note*: No unit tests rely on this method!
    //         You may delete / ignore / change it.
    // Tip: this may help to implement `Rule::dangling`!
    fn as_var(&self) -> Option<&VarSymb> {
        match self {
            VarOrCon::Var(v) => Some(v),
            VarOrCon::Con(_) => None,
        }
    }
}

impl Rule {
    /// Return all the variables anywhere in the body of this rule.
    // *Note*: No unit tests rely on this method!
    //         You may delete / ignore / change it.
    // Tip: this may help to implement `Rule::dangling`!
    fn body_vars(&self) -> impl Iterator<Item = &VarSymb> {
        self.body
            .iter()
            .flat_map(|atom| atom.args.iter())
            .filter_map(VarOrCon::as_var)
    }
}

#[cfg(test)]
mod test {

    use crate::{dangling::DanglingCheck, test_utils::*};

    #[test]
    fn dangling_program_none_0() {
        for p in [
            program([]),
            program([rule(vatom("p", []), [])]),
            program([rule(vatom("p", []), []), rule(vatom("vbb", []), [])]),
            program([rule(vatom("p", []), [vatom("doink", [])])]),
            program([rule(vatom("p", []), [vatom("bar", []), vatom("bing", [])])]),
        ] {
            assert!(p.dangling().is_none())
        }
    }

    #[test]
    fn dangling_program_none_1() {
        for p in [
            program([]),
            program([rule(vatom("p", [c("a")]), [])]),
            program([rule(vatom("p", [c("a"), c("y"), c("z")]), [])]),
            program([rule(vatom("p", []), [vatom("baz", [v("A"), v("P")])])]),
        ] {
            assert!(p.dangling().is_none())
        }
    }

    #[test]
    fn dangling_program_none_2() {
        for p in [
            program([rule(vatom("p", [v("X")]), [vatom("p", [v("X")])])]),
            program([rule(vatom("p", [v("X")]), [vatom("p", [v("X"), v("Y")])])]),
            program([rule(
                vatom("p", [v("X"), c("whee"), v("Y")]),
                [vatom("p", [v("X"), v("Y")])],
            )]),
        ] {
            assert!(p.dangling().is_none())
        }
    }

    #[test]
    fn dangling_program_some_0() {
        let p = program([rule(vatom("p", [v("X")]), [])]);
        let possible: &[_] = &["X"];

        match p.dangling() {
            None => panic!("failed to report dangling {p:#?}. Options were {possible:?}"),
            Some(v) => assert!(possible.iter().find(|&s| s == &v.0).is_some()),
        }
    }

    #[test]
    fn dangling_program_some_1() {
        let p = program([rule(vatom("p", [v("X"), v("Y")]), [])]);
        let possible: &[_] = &["X", "Y"];
        match p.dangling() {
            None => panic!("failed to report dangling {p:#?}. Options were {possible:?}"),
            Some(v) => assert!(possible.iter().find(|&s| s == &v.0).is_some()),
        }
    }

    #[test]
    fn dangling_program_some_2() {
        let p = program([rule(
            vatom("p", [v("X"), v("Y"), v("Z"), v("Y")]),
            [vatom("q", [v("X")]), vatom("q", [v("Y")])],
        )]);
        let possible: &[_] = &["Z"];

        match p.dangling() {
            None => panic!("failed to report dangling {p:#?}. Options were {possible:?}"),
            Some(v) => assert!(possible.iter().find(|&s| s == &v.0).is_some()),
        }
    }

    #[test]
    fn dangling_program_some_3() {
        let p = program([rule(
            vatom("foo", [v("hello"), v("X"), v("howdy")]),
            [vatom("foo", [v("hello"), v("x"), v("howdy")])],
        )]);
        let possible: &[_] = &["X"];

        match p.dangling() {
            None => panic!("failed to report dangling {p:#?}. Options were {possible:?}"),
            Some(v) => assert!(possible.iter().find(|&s| s == &v.0).is_some()),
        }
    }
}
