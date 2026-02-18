// Tip: see the unit tests for detailed positive and negative
//      example input-output pairs!

/// Return a sub-slice of the input string, but with
/// all LEADING whitespace (' ', '\t', '\n', stc.) stripped off!
// Tip: Rust strings have LOADS of useful utilities!
//      It is better for everybody if you try to re-use what they give you!
//      Somebody else already worried about what counts as whitespace.
pub fn strip_leading_whitespace(s: &str) -> &str {
    s.trim_start()
}

/// Given one string, return a vector of slices into the input string
/// which are the result of splitting the input at the given separator character.
pub fn split_at(s: &str, sep: char) -> Vec<&str> {
    s.split(sep).collect()
}

/// Given the following enum type definition ...
#[derive(Debug, Eq, PartialEq)]
pub enum Case {
    Lowercase,
    Uppercase,
}
/// ... return a vector of `Case` elements, classifying
/// the each character in the input string into lowercase / uppercase
/// OR none if it is not a Latin alphabetic character!
// Tip: the standard string has most of what you will need!
// Tip: can the standard iterator adaptor methods help you here?
//      (https://doc.rust-lang.org/std/iter/trait.Iterator.html)
pub fn case_sequence(s: &str) -> Vec<Option<Case>> {
    s.chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                Some(Case::Lowercase)
            } else if c.is_ascii_uppercase() {
                Some(Case::Uppercase)
            } else {
                None
            }
        })
        .collect()
}

/// Given an immutable string slice, construct a
/// new string that is the same as the input, but where
/// each original character `c` is replaced by string X
/// whenever `replace(c) == Some(X)`.
pub fn connect_replacements(
    inside: &str,
    replace: &mut impl FnMut(char) -> Option<String>,
) -> String {
    inside
        .chars()
        .map(|c| replace(c).unwrap_or_else(|| c.to_string()))
        .collect()
}

/// Given the abstract syntax of "person" structures ...
pub struct Person<'a> {
    alphabetic_name: &'a str,
}
/// ... Parse one person from the input string, which is
/// formatted as "Person" and then "<" and then the name and then ">",
/// all with whitespace anywhere between the tokens.
// Tip: check the unit tests to see a bunch of concrete cases.
pub fn parse_person<'a>(s: &'a str) -> Option<Person<'a>> {
    let s = s.trim_start();
    let s = s.strip_prefix("Person")?.trim_start();
    let s = s.strip_prefix('<')?.trim_start();
    let name_end = s.find('>')?;
    let (name, rest) = s.split_at(name_end);
    let name = name.trim();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    if !rest.starts_with('>') {
        return None;
    }
    Some(Person {
        alphabetic_name: name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_leading_whitespace_0() {
        assert_eq!("howdy! ", strip_leading_whitespace("   howdy! "))
    }

    #[test]
    fn strip_leading_whitespace_1() {
        assert_eq!(
            "cow \n\n. ",
            strip_leading_whitespace("\n\n\t \ncow \n\n. ")
        )
    }

    #[test]
    fn split_at_0() {
        assert_eq!(
            &["woah", " there!"],
            split_at("woah, there!", ',').as_slice()
        )
    }

    #[test]
    fn split_at_1() {
        assert_eq!(&["", "h", ""], split_at(".h.", '.').as_slice())
    }

    #[test]
    fn split_at_2() {
        assert_eq!(
            &["gwefw89hd s  sds "],
            split_at("gwefw89hd s  sds ", '&').as_slice()
        )
    }

    #[test]
    fn case_sequence_0() {
        assert_eq!(&[] as &[Option<Case>], case_sequence("").as_slice());
    }

    #[test]
    fn case_sequence_1() {
        assert_eq!(&[None, None, None], case_sequence(",6!").as_slice());
    }

    #[test]
    fn case_sequence_2() {
        assert_eq!(
            &[Some(Case::Uppercase), None],
            case_sequence("H2").as_slice()
        );
    }

    #[test]
    fn case_sequence_3() {
        assert_eq!(
            &[
                Some(Case::Uppercase),
                None,
                Some(Case::Lowercase),
                Some(Case::Lowercase),
                None
            ],
            case_sequence("X nm ").as_slice()
        );
    }

    #[test]
    fn connect_replacements_0() {
        assert_eq!(
            "",
            connect_replacements("cow", &mut |_| Some(String::new()))
        )
    }

    #[test]
    fn connect_replacements_1() {
        assert_eq!(
            "",
            connect_replacements("", &mut |_| Some(String::from("iguana")))
        )
    }

    #[test]
    fn connect_replacements_2() {
        for s in ["hahaha", "h7d ds[d  ]", "777FF440kff", "WAH"] {
            assert_eq!(s, connect_replacements(s, &mut |_| None))
        }
    }

    #[test]
    fn connect_replacements_3() {
        assert_eq!(
            "BANANA",
            connect_replacements("banana", &mut |c| Some(format!(
                "{}",
                c.to_ascii_uppercase()
            )))
        )
    }

    #[test]
    fn connect_replacements_4() {
        assert_eq!(
            "b!?n!?n!?",
            connect_replacements("banana", &mut |c| if c == 'a' {
                Some(String::from("!?"))
            } else {
                None
            })
        )
    }

    #[test]
    fn parse_person_0() {
        for (expected_name, good_input) in [
            ("sarah", "Person<sarah>"),
            ("AMY", "Person<AMY>"),
            ("Amy", "Person<Amy>"),
            ("Bob", "Person<Bob>"),
            ("Bob", "  Person <    Bob  > "),
            ("Bob", "    Person<  Bob    >"),
            ("Sue", "Person<Sue> (extra garbage!)"),
            ("Sue", "Person<Sue> Person<Bob>"),
        ] {
            assert_eq!(
                Some(expected_name),
                parse_person(good_input).map(|p| p.alphabetic_name)
            )
        }
    }

    #[test]
    fn parse_person_1() {
        for bad_input in &[
            "<Bob>",
            "Person Bob",
            "Person<Bob",
            "Person>Bob>",
            "Person<Bob<",
            "Person<Bob Marley>",
            "Person<Bob!>",
            "?Person<Bob>",
            "Person<Bob123>",
        ] {
            assert!(parse_person(bad_input).is_none())
        }
    }
}
