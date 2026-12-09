#![warn(clippy::all, rust_2018_idioms)]

pub mod app;
pub mod data;
pub mod geometry;
pub mod screen;

pub use app::UnmineApp;

#[cfg(feature = "benchmark")]
pub mod benchmark;
mod renderer;
mod theme;
