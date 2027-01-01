//! Build-time discovery and source generation.
/// Compile command source registries.
#[cfg(feature = "build")]
pub mod build;
/// Generate product-specific files and templates.
pub mod generator;
