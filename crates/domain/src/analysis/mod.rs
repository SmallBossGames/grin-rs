//! Numerical analysis helpers (C# `Grin.Domain.Analysis`).

pub mod derivatives;
pub mod integration;
pub mod intersection_searcher;

pub use derivatives::{DerivativeError, both_derivatives, left_derivative, right_derivative};
pub use integration::trapeze;
pub use intersection_searcher::find_intersections;
