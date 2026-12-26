//! Programme d'évolution de programmes (Linear GP) pour CartPole.
//!
//! - `encoding` : format du génome (registres, entrées, opérations, décodage)
//! - `program` : exécution d'un programme décodé
//! - `evaluation` : score d'un programme sur des épisodes CartPole
//! - `evolution` : entraînement par sélection + mutation

pub mod config;
pub mod encoding;
pub mod program;
pub mod evaluation;
pub mod evolution;