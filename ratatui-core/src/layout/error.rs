use kasuari::AddConstraintError;
use thiserror::Error;

/// An error from splitting an area with a [`Layout`](crate::layout::Layout).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum LayoutError {
    /// The layout has a different number of constraints than the number of rects asked for.
    #[error("invalid number of rects: expected {expected}, found {found}")]
    WrongNumberOfRects {
        /// The number of rects asked for.
        expected: usize,
        /// The number of rects in the layout.
        found: usize,
    },

    /// The solver failed to find a layout. This is a bug in the solver, so please report it.
    #[error("failed to solve the layout: {0}")]
    Solver(SolverError),
}

/// The reason the solver failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct SolverError(alloc::string::String);

impl From<AddConstraintError> for LayoutError {
    fn from(error: AddConstraintError) -> Self {
        use alloc::string::ToString;
        Self::Solver(SolverError(error.to_string()))
    }
}
