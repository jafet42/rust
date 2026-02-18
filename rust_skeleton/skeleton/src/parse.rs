use super::*;

// Tip: our approach to parsing is designed to resemble the Nom Rust library
// (https://crates.io/crates/nom), which is popular in the Rust community.
// To keep things simple, we choose not to import `nom`, and instead
// we hand-make just the small part of `nom` that we need!

/// The result of trying to parse type `T` from a string.
/// Some((t, s)) represents:
/// - `t: T`: the successfully parsed value
/// - `s: &str`: the suffix of the input that is left over.
/// For example, `bool::parse("true??")` would give `Some((true, "??"))`.
/// For example, `bool::parse("wah")` would give `None`.
pub type Res<'a, T> = Option<(T, &'a str)>;

/// This trait is implemented by types that you can try to parse from a string
pub trait Parse: Sized {
    /// Try to parse `t: T` from the string.
    /// If successful, return some `Some((t, s2))` value,
    /// where `s2: &str` is the suffix of `s` that was not parsed.
    fn parse(s: &str) -> Res<'_, Self>;
}

/// This is utility function: map a given function `f` over the parsed result
/// of type `A` to a new result of type `B` without changing the
/// remainder string at all.
/// This is handy for combining and re-using parse methods.
/// For example, `map_res(|x| x+1, Some((2, "wah")))` gives `Some((3, "wah")).
fn map_res<A, B>(f: impl FnOnce(A) -> B, res: Res<A>) -> Res<B> {
    let (a, s) = res?;
    Some((f(a), s))
}

/// Parse a Datalog constant / variable identifier ONLY IF
/// the first input character satisfies the predicate `first_chat`.
// Tip: this is one possible way to implement much of
//      `ConSymb::parse` and `VarSymb::parse` at the same time!
//      If you find your own way, feel free to ignore / delete this function.
fn parse_ident(s: &str, first_char: fn(char) -> bool) -> Res<'_, String> {
    let s = s.trim_start();
    let first = s.chars().next()?;
    if !first_char(first) {
        return None;
    }

    let mut end = first.len_utf8();
    for c in s[end..].chars() {
        if c.is_ascii_alphanumeric() {
            end += c.len_utf8();
        } else {
            break;
        }
    }
    Some((s[..end].to_string(), &s[end..]))
}

impl Parse for ConSymb {
    /// Try to parse a Datalog constant symbol from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        map_res(ConSymb, parse_ident(s, |c| c.is_ascii_lowercase()))
    }
}
impl Parse for VarSymb {
    /// Try to parse a Datalog variable symbol from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        map_res(VarSymb, parse_ident(s, |c| c.is_ascii_uppercase()))
    }
}

impl Parse for VarOrCon {
    /// Try to parse either a Datalog constant or variable symbol from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        if let Some((v, rest)) = VarSymb::parse(s) {
            Some((VarOrCon::Var(v), rest))
        } else {
            map_res(VarOrCon::Con, ConSymb::parse(s))
        }
    }
}

/// A handy utility: given `f`, a parser of `T`-type values,
/// parse the given `s: &str` into the longest possible sequence of
/// `T`-type values separated by `sep: char`.
/// For example,
///   `delimited("1, 2x", ';')` would give `Some((vec![1, 2]), "x")`
///   if  `f("1; 2x")` would give `Some((1, "; 2x"))`
///   and `f("2x")`    would give `Some((2, "x"))`
// Tip: This may be useful in implementing `VAtom::parse`, `Rule::parse`, and `Program::parse`.
//      If not, feel free to delete this function!
pub fn delimited<T>(mut s: &str, sep: char, f: fn(&str) -> Res<T>) -> Res<'_, Vec<T>> {
    let mut out = vec![];

    if let Some((first, rest)) = f(s) {
        out.push(first);
        s = rest;
    } else {
        return Some((out, s));
    }

    loop {
        let s1 = s.trim_start();
        if !s1.starts_with(sep) {
            break;
        }
        let s2 = &s1[sep.len_utf8()..];
        let (next, rest) = f(s2)?;
        out.push(next);
        s = rest;
    }

    Some((out, s))
}

impl Parse for VAtom {
    /// Try to parse either a Datalog atom from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        let (pred, mut rest) = ConSymb::parse(s)?;
        rest = rest.trim_start();

        if !rest.starts_with('(') {
            return Some((VAtom { pred, args: vec![] }, rest));
        }

        rest = &rest[1..];
        rest = rest.trim_start();

        let args = if rest.starts_with(')') {
            vec![]
        } else {
            let (args, r) = delimited(rest, ',', VarOrCon::parse)?;
            rest = r.trim_start();
            args
        };

        if !rest.starts_with(')') {
            return None;
        }
        rest = &rest[1..];

        Some((VAtom { pred, args }, rest))
    }
}

impl Parse for Rule {
    /// Try to parse either a Datalog rule from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        let (head, mut rest) = VAtom::parse(s)?;
        rest = rest.trim_start();

        let body = if let Some(next) = rest.strip_prefix(":-") {
            rest = next;
            let (body, r) = delimited(rest, ',', VAtom::parse)?;
            rest = r;
            body
        } else {
            vec![]
        };

        rest = rest.trim_start();
        if let Some(next) = rest.strip_prefix('.') {
            rest = next;
        }

        Some((Rule { head, body }, rest))
    }
}

impl Parse for Program {
    /// Try to parse either a Datalog program from input string `s`
    /// if possible, also returning the unparsed suffix of `s`.
    fn parse(s: &str) -> Res<'_, Self> {
        let mut rest = s;
        let mut rules = vec![];

        loop {
            let r = rest.trim_start();
            if r.is_empty() {
                return Some((Program { rules }, r));
            }
            match Rule::parse(r) {
                Some((rule, new_rest)) => {
                    rules.push(rule);
                    rest = new_rest;
                }
                None => {
                    if rules.is_empty() {
                        return None;
                    }
                    return Some((Program { rules }, r));
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{parse::Parse, test_utils::*, *};

    #[test]
    fn parse_con_symb_0() {
        // Trying to parse these strings as constant symbols should fail
        for bad_input in ["", "X", "2", "!!!", ".", "(", "<<", "2foo"] {
            assert_eq!(None, ConSymb::parse(bad_input))
        }
    }

    #[test]
    fn parse_con_symb_1() {
        for (input, e_con_str, e_rest) in [
            ("x", "x", ""),
            ("fooBar", "fooBar", ""),
            ("  hi   ", "hi", "   "),
            ("fg3H3JhgHj65f", "fg3H3JhgHj65f", ""),
            ("foo foo", "foo", " foo"),
            ("foo()", "foo", "()"),
            ("   foo() ? ", "foo", "() ? "),
        ] {
            match ConSymb::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((con, rest)) => {
                    assert_eq!(e_con_str, &con.0);
                    assert_eq!(e_rest, rest);
                }
            }
        }
    }

    #[test]
    fn parse_var_symb_0() {
        for bad_input in ["", "c", "2", "!!!", ".", "(", "<<", "2Foo"] {
            assert_eq!(None, VarSymb::parse(bad_input))
        }
    }

    #[test]
    fn parse_var_symb_1() {
        for (input, e_var_str, e_rest) in [
            ("X", "X", ""),
            ("Person", "Person", ""),
            ("  Y   ", "Y", "   "),
            ("FhGTf7hj", "FhGTf7hj", ""),
            ("Guy Goo", "Guy", " Goo"),
            ("Goo()", "Goo", "()"),
            ("   Wah() ? ", "Wah", "() ? "),
        ] {
            match VarSymb::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((var, rest)) => {
                    assert_eq!(e_var_str, &var.0);
                    assert_eq!(e_rest, rest);
                }
            }
        }
    }

    #[test]
    fn parse_vatom_0() {
        for bad_input in ["", "C", "2", "!!!", ".", "(", "<<", "2Foo"] {
            assert_eq!(None, VAtom::parse(bad_input))
        }
    }

    #[test]
    fn parse_vatom_1() {
        for (input, e_vatom) in [
            ("x", vatom("x", [])),
            ("foo()", vatom("foo", [])),
            ("foo(  )", vatom("foo", [])),
            ("foo  ()", vatom("foo", [])),
            ("   f2  ", vatom("f2", [])),
            ("   f2()??", vatom("f2", [])),
        ] {
            match VAtom::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((vatom, _)) => assert_eq!(e_vatom, vatom),
            }
        }
    }

    #[test]
    fn parse_vatom_2() {
        for (input, e_vatom) in [
            ("x(a)", vatom("x", [c("a")])) ,
            ("x(  a  )", vatom("x", [c("a")])) ,
            ("x(  a  ,b  )", vatom("x", [c("a"), c("b")])) ,
            ("x(  x7  ,  c  )", vatom("x", [c("x7"), c("c")])) ,
        ] {
            match VAtom::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((vatom, _)) => assert_eq!(e_vatom, vatom),
            }
        }
    }

    #[test]
    fn parse_vatom_3() {
        for (input, e_vatom) in [
            ("x(a)", vatom("x", [c("a")])) ,
            ("x(Z)", vatom("x", [v("Z")])) ,
            ("x ( Z ) ", vatom("x", [v("Z")])) ,
            ("x(  aa , Wah  )", vatom("x", [c("aa"), v("Wah")])) ,
            (
                "x(A,B,C,D,x)",
                vatom("x", [v("A"), v("B"), v("C"), v("D"), c("x")]),
            ),
        ] {
            match VAtom::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((vatom, _)) => assert_eq!(e_vatom, vatom),
            }
        }
    }

    #[test]
    fn parse_rule_0() {
        for bad_input in ["", "C", ":-", "..", ".", "(", "<<", "2Foo"] {
            assert_eq!(None, Rule::parse(bad_input))
        }
    }

    #[test]
    fn parse_rule_1() {
        for (input, e_rule) in [
            ("x", rule(vatom("x", []), [])),
            ("x  :-  ", rule(vatom("x", []), [])),
            ("cool(X,Z) ", rule(vatom("cool", [v("X"), v("Z")]), [])),
            ("f(X) :- . ", rule(vatom("f", [v("X")]), [])),
        ] {
            match Rule::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((rule, _)) => assert_eq!(e_rule, rule),
            }
        }
    }

    #[test]
    fn parse_rule_2() {
        for (input, e_rule) in [
            ("  x()  :-  x ", rule(vatom("x", []), [vatom("x", [])])),
            (
                "foo :- bar(X)",
                rule(vatom("foo", []), [vatom("bar", [v("X")])]),
            ),
            (
                "foo(a,boo,c) :- bar(X,Y,z).",
                rule(
                    vatom("foo", [c("a"), c("boo"), c("c")]),
                    [vatom("bar", [v("X"), v("Y"), c("z")])],
                ),
            ),
            (
                "foo(a,boo,c) :- x, zop(k2), x . ",
                rule(
                    vatom("foo", [c("a"), c("boo"), c("c")]),
                    [vatom("x", []), vatom("zop", [c("k2")]), vatom("x", [])],
                ),
            ),
        ] {
            match Rule::parse(input) {
                None => panic!("parse failed for {input:?}"),
                Some((rule, _)) => assert_eq!(e_rule, rule),
            }
        }
    }
}
