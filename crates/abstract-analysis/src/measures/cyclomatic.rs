//! Cyclomatic complexity, which counts the decisions an author writes.

use super::functions::Decision;
use crate::language::Construct;

/// What a construct adds to the CC of its function.
pub(super) fn adds(construct: Construct) -> usize {
    match construct {
        Construct::Condition
        | Construct::ElseIf
        | Construct::Elif
        | Construct::ErrorHandler
        | Construct::QuietDecision
        | Construct::LetElse
        | Construct::Loop
        | Construct::Arm
        | Construct::Guard
        | Construct::BooleanOperator => 1,
        // Its arms are what add. An `else` adds nothing, its `if` already did.
        Construct::MultiwayBranch
        | Construct::Else
        | Construct::BooleanGroup
        | Construct::LabelledJump
        | Construct::Comment
        | Construct::StringLiteral
        | Construct::Function
        | Construct::Closure
        | Construct::Namespace => 0,
    }
}

/// Whether the only decision is one multi-way branch, so that the function is a
/// lookup.
pub(super) fn is_lookup(decisions: &[Decision]) -> bool {
    let branches = decisions
        .iter()
        .filter(|decision| decision.construct == Construct::MultiwayBranch)
        .count();
    branches == 1
        && decisions.iter().all(|decision| {
            matches!(
                decision.construct,
                Construct::MultiwayBranch | Construct::Arm
            )
        })
}

/// The CC of a function with these decisions.
pub(super) fn cc(decisions: &[Decision]) -> usize {
    1 + decisions
        .iter()
        .map(|decision| adds(decision.construct))
        .sum::<usize>()
}
