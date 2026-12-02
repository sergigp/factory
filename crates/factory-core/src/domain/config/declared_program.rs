/// The program a declared check or command runs first, and the first
/// declaration that uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredProgram {
    pub program: String,
    /// Where it is declared: "the build command", "the planning check
    /// 'plan validates'".
    pub used_by: String,
}
