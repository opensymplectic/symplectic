/// Coordinate ordering of a canonical symplectic space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateOrdering {
    /// Coordinates ordered as (q₁, ..., qₙ, p₁, ..., pₙ).
    Grouped,

    /// Coordinates ordered as (q₁, p₁, ..., qₙ, pₙ).
    Interleaved,
}
