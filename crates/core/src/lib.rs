#![forbid(unsafe_code)]
//! Deterministic, renderer-independent game simulation primitives.

mod fov;
mod generation;
mod grid;
mod run;
mod turn;

pub use fov::{FieldOfView, compute_fov};
pub use generation::{GenerationAlgorithm, generate_map};
pub use grid::{Cell, Grid, Point};
pub use run::{
    Action, Biome, GameRun, Item, LogCategory, LogEntry, Monster, MonsterKind, PlayerClass,
    RunStatus,
};
pub use turn::{ActionCost, ActorId, TurnQueue};
