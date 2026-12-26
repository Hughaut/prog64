//! Paramètres de configuration pour l'entrainement des programmes

/// Paramètres d'entrainement
/// Seed de base
pub const BASE_SEED: u64 = 1;
/// Taille de la population
pub const POPULATION_SIZE: u64 = 100;
/// Nombre d'épisodes par évaluation
pub const NB_EPISODES_PER_EVAL: u64 = 10;
/// Taux de mutation pour chaque bit du programme
pub const MUTATION_RATE: f32 = 0.05;
/// Nombre de générations d'entrainement
pub const NB_GENERATIONS: u64 = 100;
/// Ratio de survivants après chaque génération
pub const SURVIVOR_RATIO: f32 = 0.5;