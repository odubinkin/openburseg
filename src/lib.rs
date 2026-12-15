//! The OpenBurseg engine runs on named, extracted game data.
#![forbid(unsafe_code)]
pub mod assets;
pub mod audio;
pub mod battlefield;
pub mod campaign;
pub mod catalog;
pub mod emc;
pub mod mission;
pub mod pause;
pub mod presentation;
pub mod resources;
pub mod screens;
pub mod startup;
pub mod tutorial;
pub mod world;

#[cfg(test)]
mod test_fixtures;
