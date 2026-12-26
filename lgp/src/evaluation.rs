use crate::config::{NB_EPISODES_PER_EVAL, BASE_SEED};
use crate::program::Program;
use env::{cartpole::CartPole, pcgrng::PCGRng, Environment};

/// Fonction d'évaluation d'un programme
/// Elle joue un épisode complet et retourne le nombre de pas effectués
/// On utilise env.resest pour initialiser l'environnement aléatoirement
/// Puis on exectute le programme jusqu'à ce que donne = true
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

pub fn evaluate_population(population: &[Program]) -> Vec<(Program, env::Score)> {
    let mut scored = Vec::with_capacity(population.len());

    for program in population {
        let mut total = 0.0;
        
        for episode in 0..NB_EPISODES_PER_EVAL {
            let mut episode_rng = PCGRng::seed(BASE_SEED + episode as u64); // Seed unique pour chaque épisode
            let mut env = CartPole::default();
            let score = evaluate_program(program, &mut env, &mut episode_rng);
            total += score;
        }
        scored.push((*program, total / NB_EPISODES_PER_EVAL as f32));
    }
    scored
}