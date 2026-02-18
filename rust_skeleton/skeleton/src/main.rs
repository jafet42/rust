mod dangling;
mod format;
mod parse;
mod reasoning;

// This module contains your puzzles.
mod utils;

// This module contains utilities that the main unit tests
// rely on. We use it for grading, too, so please leave it alone :)
#[cfg(test)]
mod test_utils;

/// Variants of the standard `HashSet` and `HashMap` which
/// we suggest that you use, because their elements will
/// be in a stable order, so your unit tests always behave the same!
use indexmap::{IndexMap, IndexSet};

/// `VarSymb` is the type of Datalog variables
#[derive(Hash, Clone, Eq, PartialEq, Debug)]
pub struct VarSymb(pub String);

/// `ConSymb` is the type of Datalog constants
#[derive(Hash, Clone, Eq, PartialEq, Debug)]
pub struct ConSymb(pub String);

/// `VarOrCon` is either a variable or constant string.
/// For example, the arguments to atoms are of this type.
#[derive(Hash, Clone, Eq, PartialEq, Debug)]
pub enum VarOrCon {
    Var(VarSymb),
    Con(ConSymb),
}

/// This is an `Atom` type that is generic over
/// its argument type. In the project we use two
/// concrete instances of this type:
/// - Atom<ConSymb> is an atom with constants but without variables.
///   For example, the output of the interpreter is a list of these.
/// - Atom<VarOrCon> is an atom with constants or variables.
///   For example, the input program rules contain these.
#[derive(Hash, Eq, PartialEq, Debug)]
pub struct Atom<A> {
    pub pred: ConSymb,
    pub args: Vec<A>,
}

/// `CAtom` is just a short name for `Atom<ConSymb>`
pub type CAtom = Atom<ConSymb>;

/// `VAtom` is just a short name for `Atom<VarOrCon>`
pub type VAtom = Atom<VarOrCon>;

/// This is the in-memory representation of a
/// single Datalog rules. These are constructed
/// by parsing, and used by the other steps:
/// - checking dangling variables
/// - computing the truths
#[derive(Debug, Eq, PartialEq)]
struct Rule {
    head: VAtom,
    body: Vec<VAtom>,
}

/// This is the in-memory representation of a
/// Datalog program (which maybe has dangling variables).
/// Data of this type is the result of the main parser: `Program::parse`.
#[derive(Debug)]
struct Program {
    rules: Vec<Rule>,
}

/// This is a simple helper function that reads an entire input file
/// from the path given by the user as the first argument.
/// You don't really have to worry about this. The unit tests don't use it.
fn read_arg1_file_to_string() -> Result<String, ReadProgramError> {
    use ReadProgramError::*;
    let path = std::env::args().nth(1).ok_or(ExpectedInputPathArg)?;
    let mut file = std::fs::File::open(path).map_err(OpenFileError)?;
    let mut contents = String::new();
    use std::io::Read;
    file.read_to_string(&mut contents).map_err(FileReadError)?;
    Ok(contents)
}

/// `ReadProgramError` values represent the ways the
/// `read_arg1_file_to_string` function can fail.
#[derive(Debug)]
enum ReadProgramError {
    ExpectedInputPathArg,
    OpenFileError(std::io::Error),
    FileReadError(std::io::Error),
}

/// `MainError` values represent the ways the
/// `main` function can fail.
/// Note that one variant wraps `ReadProgramError`, defined above.
#[derive(Debug)]
enum MainError {
    ReadProgram(ReadProgramError),
    ParseFailed,
    UnboundVariable(VarSymb),
}

/// This is the entrypoint of your program.
/// When you execute `cargo run`, this is what is executed!
///
/// Run your (finished) program from the command line as `cargo run`
/// or build it first (`cargo build --release`) to acquire an executable in `target/release/` which
/// you can then run repeatedly.
///
/// Run the program with a file path to your input Datalog program as argument #1.
/// For example, `cargo run ./examples/eg1.dl`.
fn main() -> Result<(), MainError> {
    // Bring `MainError::ReadProgram`, `MainError::ParseFailed` ... into scope
    // to make the following lines easier to read.
    use MainError::*;

    let file_contents: String = read_arg1_file_to_string().map_err(ReadProgram)?;
    println!("FILE CONTENTS {file_contents:?}");

    // You must implement `Program::parse` in `src/parse.rs`!
    use parse::Parse;
    let (program, unparsed) = Program::parse(&file_contents).ok_or(ParseFailed)?;
    println!("PROGRAM {program}");

    if !unparsed.trim().is_empty() {
        println!("WARNING! Some input was not consumed: {unparsed:?}");
    }

    // You must implement `Program::dangling` in `src/dangling.rs`!
    use dangling::DanglingCheck;
    program
        .no_dangling()
        .map_err(VarSymb::clone)
        .map_err(UnboundVariable)?;

    // You must implement `Program::all_truths` in `src/dangling.rs`!
    let truths: IndexSet<CAtom> = program.all_truths();

    // You must implement `std::fmt::Display` for `IndexSet<CAtom>` in `src/format.rs`!
    use format::Separate;
    Ok(println!("TRUTHS: {}", truths.separate(", ")))
}
