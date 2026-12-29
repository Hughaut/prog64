//! Module d'évaluation des programmes et de la population

use crate::config::{NB_EPISODES_PER_EVAL, BASE_SEED};
use crate::program::Program;
use env::{cartpole::CartPole, pcgrng::PCGRng, Environment};

/// Fonction d'évaluation d'un programme
/// Elle joue un épisode complet et retourne le nombre de pas effectués
/// On utilise env.resest pour initialiser l'environnement aléatoirement
/// Puis on exectute le programme jusqu'à ce que donne = true
/// Il réinitialise l'environnement et le score est la somme de pas tenus (1 point par pas)
pub fn evaluate_program(program: &Program, env: &mut CartPole, rng: &mut PCGRng) -> env::Score {
    let mut total_reward = 0.0;
    let mut done = false;

    let mut state = env.reset(rng);

    while !done {
        let inputs = state;
        let action = program.run(inputs);
        let reward;
        (state, reward, done) = env.step(action, rng);
        total_reward += reward;
    }

    total_reward
}

/// Fonction d'évaluation d'une population de programmes
/// Elle retourne un vecteur de tuples (program, score) pour chaque programme de la population
/// Le score est la moyenne des scores obtenus sur NB_EPISODES_PER_EVAL épisodes
/// On utilise une seed différente pour chaque épisode pour garantir la diversité des évaluations
/// On utilise un offset de seed pour chaque génération pour garantir la diversité des évaluations entre générations
pub fn evaluate_population(population: &[Program], seed_offset: u64) -> Vec<(Program, env::Score)> {
    let mut scored = Vec::with_capacity(population.len());

    for program in population {
        let mut total = 0.0;
        
        for episode in 0..NB_EPISODES_PER_EVAL {
            let mut episode_rng = PCGRng::seed(BASE_SEED + seed_offset + episode as u64); // Seed unique pour chaque épisode
            let mut env = CartPole::default();
            let score = evaluate_program(program, &mut env, &mut episode_rng);
            total += score;
        }
        scored.push((*program, total / NB_EPISODES_PER_EVAL as f32));
    }
    scored
}

// Tests unitaires pour le module d'évaluation
#[cfg(test)]
mod tests_evaluation {
    use super::*;

    /// Un programme de référence pour les tests (n'importe quel u64 convient, les tests vérifient des propriétés, pas des valeurs exactes).
    const TEST_PROGRAM: u64 = 0x0123_4567_89AB_CDEF;

    // ---------- evaluate_program ----------

    #[test]
    fn test_evaluate_program_deterministe() {
        // Même programme, même seed → même score, deux exécutions séparées
        let program = Program(TEST_PROGRAM);
        let mut env1 = CartPole::default();
        let mut env2 = CartPole::default();
        let a = evaluate_program(&program, &mut env1, &mut PCGRng::seed(42));
        let b = evaluate_program(&program, &mut env2, &mut PCGRng::seed(42));
        assert_eq!(a, b);
    }

    #[test]
    fn test_evaluate_program_score_positif() {
        // Un score est une somme de rewards ; on vérifie qu'il est >= 0
        // (reward par pas positif ou nul dans CartPole).
        let program = Program(TEST_PROGRAM);
        let score = evaluate_program(&program, &mut CartPole::default(), &mut PCGRng::seed(1));
        assert!(score >= 0.0);
    }

    #[test]
    fn test_evaluate_program_programmes_identiques_meme_score() {
        // L'équité : deux programmes égaux évalués avec le même seed
        // obtiennent exactement le même score.
        let mut env1 = CartPole::default();
        let mut env2 = CartPole::default();
        let a = evaluate_program(&Program(7), &mut env1, &mut PCGRng::seed(5));
        let b = evaluate_program(&Program(7), &mut env2, &mut PCGRng::seed(5));
        assert_eq!(a, b);
    }

    // ---------- evaluate_population ----------

    #[test]
    fn test_evaluate_population_taille_et_contenu() {
        let pop = vec![Program(1), Program(2), Program(3)];
        let scored = evaluate_population(&pop, 0);
        assert_eq!(scored.len(), pop.len() as usize);
        for (program, _) in &scored {
            assert!(pop.contains(program));
        }
    }

    #[test]
    fn test_evaluate_population_deterministe() {
        // Deux évaluations de la même population donnent les mêmes scores
        let pop = vec![Program(1), Program(2), Program(3)];
        let a = evaluate_population(&pop, 0);
        let b = evaluate_population(&pop, 0);
        assert_eq!(a, b);
    }

    #[test]
    fn test_evaluate_population_programmes_identiques_meme_score() {
        // La propriété d'équité au niveau population : grâce aux seeds partagés (BASE_SEED + épisode), des programmes identiques
        // obtiennent exactement le même score, quel que soit leur ordre.
        let pop = vec![Program(42), Program(42), Program(42)];
        let scored = evaluate_population(&pop, 0);
        assert_eq!(scored[0].1, scored[1].1);
        assert_eq!(scored[1].1, scored[2].1);
    }

    #[test]
    fn test_evaluate_population_moyenne_sur_les_episodes() {
        // Le score retourné doit être la MOYENNE des scores des épisodes : on compare avec la somme calculée à la main via evaluate_program.
        let program = Program(TEST_PROGRAM);
        let mut somme = 0.0;
        for episode in 0..NB_EPISODES_PER_EVAL {
            let mut episode_rng = PCGRng::seed(BASE_SEED + episode as u64);
            let mut env = CartPole::default();
            somme += evaluate_program(&program, &mut env, &mut episode_rng);
        }
        let moyenne_attendue = somme / NB_EPISODES_PER_EVAL as f32;

        let scored = evaluate_population(&[program], 0);
        assert_eq!(scored[0].1, moyenne_attendue);
    }

    #[test]
    fn test_evaluate_population_score_non_negatif() {
        let pop = initial_test_population(10);
        let scored = evaluate_population(&pop, 0);
        for (_, score) in scored {
            assert!(score >= 0.0);
        }
    }

    /// Petite population de test (évite de dépendre de initial_population,
    /// qui vit dans le module evolution — ici on reste autonome).
    fn initial_test_population(n: usize) -> Vec<Program> {
        let mut rng = PCGRng::seed(1);
        (0..n).map(|_| Program(rng.next_u32() as u64)).collect()
    }
}