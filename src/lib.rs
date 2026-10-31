#![warn(clippy::all, rust_2018_idioms)]

pub mod app;
pub mod benchmark;
pub mod data;
pub mod geometry;
pub mod input;
pub mod rendering;

pub use app::UnmineApp;
