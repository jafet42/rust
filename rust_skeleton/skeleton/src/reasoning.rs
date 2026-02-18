use super::*;

impl Program {
    /// This method computes the set of truths using
    /// the program rules!
    //
    // Tip: This method must solve quite a complex problem!
    //      It helps to break implement with the help of some exta methods and functions.
    //      Take a look at the other types, functions, and methods
    //      declared in this module for some ideas!
    pub fn all_truths(&self) -> IndexSet<CAtom> {
        // Tip: iteratively or recursively, try to apply every program rule
        //      whose head atom is NOT yet true, but whose body atoms ARE already true!
        // Tip: If you are struggling, try to solve it assuming the rules have NO variables first.
        let universe = self.hebrand_universe();
        let mut truths: IndexSet<CAtom> = Default::default();

        loop {
            let mut pending: Vec<CAtom> = vec![];
            for rule in &self.rules {
                rule.try_add_truth(&truths, &universe, &mut |atom| {
                    if !truths.contains(&atom) {
                        pending.push(atom);
                    }
                });
            }

            let mut newly_added = false;
            for atom in pending {
                if truths.insert(atom) {
                    newly_added = true;
                }
            }
            if !newly_added {
                break;
            }
        }

        truths
    }
}

impl Rule {
    /// Try to use just this one program rule to compute a new truth.
    // Tip: can you think why it may be a good idea to separate:
    //      - the existing `truths` that we only read
    //      - the mutable handle for any `new` truth we construct?
    fn try_add_truth(
        &self,
        truths: &IndexSet<CAtom>,
        universe: &IndexSet<&ConSymb>,
        new: &mut impl FnMut(CAtom),
    ) {
        let vars: Vec<&VarSymb> = self.all_variables().collect();

        fn explore<'a>(
            i: usize,
            vars: &[&'a VarSymb],
            universe: &IndexSet<&'a ConSymb>,
            current: &mut IndexMapSubst<'a>,
            body: &[VAtom],
            head: &VAtom,
            truths: &IndexSet<CAtom>,
            new: &mut impl FnMut(CAtom),
        ) {
            if i == vars.len() {
                if body.iter().all(|a| truths.contains(&a.concretise(current))) {
                    let atom = head.concretise(current);
                    if !truths.contains(&atom) {
                        new(atom);
                    }
                }
                return;
            }

            let var = vars[i];
            for con in universe {
                current.insert(var, con);
                explore(i + 1, vars, universe, current, body, head, truths, new);
            }
            current.shift_remove(var);
        }

        explore(
            0,
            &vars,
            universe,
            &mut Default::default(),
            &self.body,
            &self.head,
            truths,
            new,
        );
    }
}

impl Program {
    /// Compute the "universe" of all constant symbols that
    /// occur ANYWHERE inside the program syntax.
    // Tip: the simpler Datalog inference algorithm, that we describe in the instructions,
    //      relies on being able to compute these constants!
    //      But if you are brave, you can find equivalent algorithms that do not need it;
    //      they instead compute new truths using ONLY the existing truths and the rules.
    fn hebrand_universe(&self) -> IndexSet<&ConSymb> {
        self.all_constants().collect()
    }
}

/// `lookup` is the method that characterises a map of variables to constants.
// Tip: maybe a type that implements this trait would be useful in
//      exploring and substituting the variables inside Datalog rules?
// Tip: Together, a `Rule` and a `T` where `T: LookupSubst` might give
//      you something you can treat like a substituted rule?
trait LookupSubst {
    fn lookup(&self, var: &VarSymb) -> Option<&ConSymb>;
}

/// This type stores a map of variables to constants, where both are borrowed.
// Tip: This may be a useful implementor of `LookupSubst`?
type IndexMapSubst<'a> = indexmap::IndexMap<&'a VarSymb, &'a ConSymb>;
impl LookupSubst for IndexMapSubst<'_> {
    fn lookup(&self, var: &VarSymb) -> Option<&ConSymb> {
        self.get(var).copied()
    }
}

/// This trait is implemented by types containing Datalog constants,
/// and gives a way to iterate over (borrows of) them.
// Tip: `Program::all_constants` would be very useful!
trait AllConstants {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb>;
}

impl AllConstants for ConSymb {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb> {
        std::iter::once(self)
    }
}

impl AllConstants for VarOrCon {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb> {
        match self {
            VarOrCon::Var(_) => Vec::new().into_iter(),
            VarOrCon::Con(c) => vec![c].into_iter(),
        }
    }
}

impl<T: AllConstants> AllConstants for Atom<T> {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb> {
        self.pred
            .all_constants()
            .chain(self.args.iter().flat_map(AllConstants::all_constants))
    }
}

impl AllConstants for Rule {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb> {
        self.head
            .all_constants()
            .chain(self.body.iter().flat_map(AllConstants::all_constants))
    }
}

impl AllConstants for Program {
    fn all_constants(&self) -> impl Iterator<Item = &ConSymb> {
        self.rules.iter().flat_map(AllConstants::all_constants)
    }
}

impl VAtom {
    /// At some point, somehow, you must substutute rule head atoms
    /// (of type `VAtom`) into variable-free atoms (of type `CAtom`)
    /// to implement `Program::all_truths`!
    fn concretise(&self, sub: &impl LookupSubst) -> CAtom {
        CAtom {
            pred: self.pred.clone(),
            args: self
                .args
                .iter()
                .map(|arg| match arg {
                    VarOrCon::Con(c) => c.clone(),
                    VarOrCon::Var(v) => sub
                        .lookup(v)
                        .cloned()
                        .expect("variable missing during concretise"),
                })
                .collect(),
        }
    }
}

/// This trait is implemented by types containing Datalog variables,
/// and gives a way to iterate over (borrows of) them.
// Tip: `Rule::all_constants` would be very useful!
trait AllVariables {
    fn all_variables(&self) -> impl Iterator<Item = &VarSymb>;
}

impl AllVariables for VarOrCon {
    fn all_variables(&self) -> impl Iterator<Item = &VarSymb> {
        match self {
            VarOrCon::Var(v) => vec![v].into_iter(),
            VarOrCon::Con(_) => Vec::new().into_iter(),
        }
    }
}

impl AllVariables for Atom<VarOrCon> {
    fn all_variables(&self) -> impl Iterator<Item = &VarSymb> {
        self.args.iter().flat_map(AllVariables::all_variables)
    }
}

impl AllVariables for Rule {
    fn all_variables(&self) -> impl Iterator<Item = &VarSymb> {
        self.head
            .all_variables()
            .chain(self.body.iter().flat_map(AllVariables::all_variables))
    }
}

/// A type of singly-linked lists of variable-constant pairs,
/// where both are borrows.
// Tip: If you choose to implement `Program::all_truths` recursively,
//      this type might be a handy alternative to `IndexMapSubst`
//      for storing your assignments of Datalog variables to constants!
//      If you are clever, you can avoid the heap (e.g., with `IndexMap` or `Vec`) completely!
#[derive(Copy, Clone)]
enum LinkedRefsSubst<'a> {
    Nil,
    Con {
        var: &'a VarSymb,
        con: &'a ConSymb,
        res: &'a LinkedRefsSubst<'a>,
    },
}

impl<'a> LinkedRefsSubst<'a> {
    /// Try to insert a var-con mapping into this `LinkedRefsSubst`,
    /// and return `Err()` if there is a conflicting mapping already.
    fn try_insert(&'a self, var: &'a VarSymb, con: &'a ConSymb) -> Result<Self, ()> {
        match self.lookup(var) {
            Some(existing) if existing == con => Ok(*self),
            Some(_) => Err(()),
            None => Ok(Self::Con { var, con, res: self }),
        }
    }
}
impl LookupSubst for LinkedRefsSubst<'_> {
    fn lookup(&self, find: &VarSymb) -> Option<&ConSymb> {
        match self {
            LinkedRefsSubst::Nil => None,
            LinkedRefsSubst::Con { var, con, res } => {
                if *var == find {
                    Some(con)
                } else {
                    res.lookup(find)
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{test_utils::*, *};

    fn concset<const N: usize>(array: [CAtom; N]) -> IndexSet<CAtom> {
        array.into_iter().collect()
    }

    #[test]
    fn all_truths_empty0() {
        let expected = concset([]);
        let got = program([]).all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_loop() {
        let expected = concset([]);
        let got = program([rule(vatom("x", []), [vatom("x", [])])]).all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_nope() {
        let expected = concset([]);
        let got = program([rule(vatom("x", []), [vatom("y", []), vatom("z", [])])]).all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_fact() {
        let expected = concset([catom("x", [])]);
        let got = program([rule(vatom("x", []), [])]).all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_sequence() {
        let expected = concset([catom("x", []), catom("y", [])]);
        let got = program([
            rule(vatom("x", []), []),
            rule(vatom("y", []), [vatom("x", [])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_chain() {
        let expected = concset([catom("x", []), catom("y", []), catom("z", [])]);
        let got = program([
            rule(vatom("x", []), []),
            rule(vatom("y", []), [vatom("x", [])]),
            rule(vatom("z", []), [vatom("y", [])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_const_arg() {
        let expected = concset([catom("x", ["p"]), catom("y", ["f"])]);
        let got = program([
            rule(vatom("x", [c("p")]), []),
            rule(vatom("y", [c("f")]), [vatom("x", [c("p")])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_const_args() {
        let expected = concset([catom("x", ["p", "q"]), catom("y", ["f"])]);
        let got = program([
            rule(vatom("x", [c("p"), c("q")]), []),
            rule(vatom("y", [c("f")]), [vatom("x", [c("p"), c("q")])]),
            rule(vatom("y", [c("f")]), [vatom("x", [c("p"), c("f")])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_var_args_unused() {
        let expected = concset([catom("x", ["p", "q"]), catom("y", ["f"])]);
        let got = program([
            rule(vatom("x", [c("p"), c("q")]), []),
            rule(vatom("y", [c("f")]), [vatom("x", [c("p"), c("q")])]),
            rule(vatom("y", [c("f")]), [vatom("x", [c("p"), v("X")])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_var_args_used() {
        let expected = concset([catom("x", ["p", "t"]), catom("y", ["t"])]);
        let got = program([
            rule(vatom("x", [c("p"), c("t")]), []),
            rule(vatom("y", [v("T")]), [vatom("x", [c("p"), v("T")])]),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }

    #[test]
    fn all_truths_var_args_combo() {
        let expected = concset([
            catom("p", ["a"]),
            catom("p", ["b"]),
            catom("p", ["c"]),
            catom("q", ["a", "a"]),
            catom("q", ["a", "b"]),
            catom("q", ["a", "c"]),
            catom("q", ["b", "a"]),
            catom("q", ["b", "b"]),
            catom("q", ["b", "c"]),
            catom("q", ["c", "a"]),
            catom("q", ["c", "b"]),
            catom("q", ["c", "c"]),
        ]);
        let got = program([
            rule(vatom("p", [c("a")]), []),
            rule(vatom("p", [c("b")]), []),
            rule(vatom("p", [c("c")]), []),
            rule(
                vatom("q", [v("X"), v("Y")]),
                [vatom("p", [v("X")]), vatom("p", [v("Y")])],
            ),
        ])
        .all_truths();
        assert_eq!(expected, got)
    }
}
