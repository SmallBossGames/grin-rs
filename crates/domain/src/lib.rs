//! Pure domain logic of the GrIn chart viewer.
//!
//! Zero UI dependencies: expression engine, math, transforms, wavelets,
//! file parsing, canvas model and project serialization live here.
//!
//! The module layout mirrors the C# `Grin.Domain` project
//! (`/src/Grin.Domain`), which is itself a port of the Kotlin/JavaFX
//! original. C# records map to Rust structs or enums, C# enums with
//! `EnumMember` names map to the [`kotlinx_enum!`] macro, and C# exceptions
//! map to `Result` error types.

#[macro_use]
mod kotlinx_enum;

#[cfg(test)]
mod test_support;

pub mod analysis;
pub mod canvas;
pub mod exchange;
pub mod expression;
pub mod files;
pub mod launcher;
pub mod models;
pub mod points;
pub mod points_builder;
pub mod transforms;
pub mod wavelets;
