// Tip: see the unit tests for detailed positive and negative
//      example input-output pairs!

/// Return a (clone of) the input string, but wrapped with `layers_of_brackets_around`
/// layers of round brackets.
pub fn bracketed(inside: &str, layers_of_brackets_around: u8) -> String {
    let mut out = String::new();
    for _ in 0..layers_of_brackets_around {
        out.push('(');
    }
    out.push_str(inside);
    for _ in 0..layers_of_brackets_around {
        out.push(')');
    }
    out
}

/// Given a sequence of input strings, build a single input string
/// that is the result of concatenating them all, but separated by
/// the given separator string.
pub fn separate_by(strings: &[&str], separator: &str) -> String {
    strings.join(separator)
}

/// Given a string, return the string that results from
/// reverseing each character.
// Tip: Where C strings are ASCII bytes, Rust strings are UTF8-encoded.
//      Take a look at `https://doc.rust-lang.org/std/primitive.str.html`.
pub fn reverse_chars(s: &str) -> String {
    s.chars().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bracketed_0() {
        for s in ["cow", "lamborghini", "部首", "(())))"] {
            assert_eq!(s, &bracketed(s, 0));
        }
    }

    #[test]
    fn bracketed_2() {
        assert_eq!("((cow))", &bracketed("cow", 2));
    }

    #[test]
    fn bracketed_3() {
        assert_eq!("((  cheese . ))", &bracketed("(  cheese . )", 1));
    }

    #[test]
    fn bracketed_4() {
        for x in [0, 2, 3] {
            for y in [0, 1, 5] {
                assert_eq!(
                    bracketed("duck", x + y),
                    bracketed(&bracketed("duck", x), y)
                )
            }
        }
    }

    #[test]
    fn separate_by_0() {
        let stuff = ["cow", "salami", "I am running out of silly ideas"];
        for s in stuff {
            for sep in stuff {
                assert_eq!(s, separate_by(&[s], sep))
            }
        }
    }

    #[test]
    fn separate_by_1() {
        assert_eq!("cow&&duck", separate_by(&["cow", "duck"], "&&"))
    }

    #[test]
    fn separate_by_2() {
        assert_eq!("cow & duck", separate_by(&["cow", "duck"], " & "))
    }

    #[test]
    fn separate_by_3() {
        assert_eq!("x.x.x.x.x", separate_by(&["x", "x", "x", "x", "x"], "."))
    }

    #[test]
    fn reverse_chars_0() {
        assert_eq!("abc", reverse_chars("cba"))
    }

    #[test]
    fn reverse_chars_1() {
        assert_eq!("88yusf;;首", reverse_chars("首;;fsuy88"))
    }

    #[test]
    fn reverse_chars_2() {
        for s in [
            "cow",
            "dungheap",
            "x.x.x.x__",
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "部首部首",
        ] {
            assert_ne!(s, reverse_chars(s));
            assert_eq!(s, reverse_chars(&reverse_chars(s)));
        }
    }
}
