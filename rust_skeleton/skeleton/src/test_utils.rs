/* This module supports the unit tests of your interpreter.
 * We will use (a copy of) this module to grade your work,
 * so we suggest that you do not change this file.
 */

/// This module contains utilities for building up
/// particular Datalog programs and rules.
use crate::*;

pub(crate) fn v(s: &str) -> VarOrCon {
    VarOrCon::Var(VarSymb(String::from(s)))
}

pub(crate) fn c(s: &str) -> VarOrCon {
    VarOrCon::Con(ConSymb(String::from(s)))
}
pub(crate) fn catom<const N: usize>(pred: &str, args: [&str; N]) -> CAtom {
    CAtom {
        pred: ConSymb(String::from(pred)),
        args: args.into_iter().map(String::from).map(ConSymb).collect(),
    }
}
pub(crate) fn vatom<const N: usize>(pred: &str, args: [VarOrCon; N]) -> VAtom {
    VAtom {
        pred: ConSymb(String::from(pred)),
        args: args.into_iter().collect(),
    }
}
pub(crate) fn rule<const N: usize>(head: VAtom, body: [VAtom; N]) -> Rule {
    Rule {
        head,
        body: body.into_iter().collect(),
    }
}

pub(crate) fn program<const N: usize>(rules: [Rule; N]) -> Program {
    Program {
        rules: rules.into_iter().collect(),
    }
}
