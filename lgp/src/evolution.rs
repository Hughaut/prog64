use crate::config::{POPULATION_SIZE, NB_GENERATIONS, SURVIVOR_RATIO, MUTATION_RATE};
use crate::program::Program;
use crate::evaluation::{evaluate_population};
use env::pcgrng::PCGRng;

pub fn initial_population(rng: &mut PCGRng) -> Vec<Program> {
    let mut population = Vec::with_capacity(POPULATION_SIZE as usize);
    for _ in 0..POPULATION_SIZE {
        let program = Program((rng.next_u32() as u64) | ((rng.next_u32() as u64) << 32));
        population.push(program);
    }
    population
}

fn select_survivors(scored: &[(Program, env::Score)]) -> Vec<Program> {
    // On choisi le nombre de survivants en fonction du ratio
    let nb_survivors = ((scored.len() as f32) * SURVIVOR_RATIO) as usize;

    // On prends les nb_survivors meilleurs programmes, la liste est déjà triée
    // On garde les programmes avec les meilleurs scores
    scored.iter()
        .take(nb_survivors)
        .map(|(p, _)| *p)
        .collect()
}

/// Fonction de mutation d'un programme
/// Chaque bit du programme a une probabilité MUTATION_RATE d'être inversé
/// On utilise un masque pour déterminer quels bits seront mutés, puis on applique ce masque au programme original avec un XOR.
pub fn mutate (program: &Program, rng: &mut PCGRng) -> Program {
    let mut mask : u64 = 0;

    for i in 0..64 {
        if (rng.next_u32() as f32) / (u32::MAX as f32) < MUTATION_RATE {
            mask |= 1u64 << i;
        }
    }
    Program(program.0 ^ mask)
}
/// Fonction de génération de la prochaine génération de programmes
/// On prend les survivants et on génère de nouveaux programmes en les mutatant
/// On continue jusqu'à ce que la taille de la population soit atteinte
pub fn next_generation(survivors: &[Program], rng : &mut PCGRng) -> Vec<Program> {
    let mut next: Vec<Program> = survivors.to_vec();

    while next.len() < POPULATION_SIZE as usize {
        let parent = &survivors[(rng.next_u32() as usize) % survivors.len()];
        next.push(mutate(parent, rng));
    }
    next
}

pub fn train(rng: &mut PCGRng) -> Program {
    let mut population = initial_population(rng);

    for generation in 1..=NB_GENERATIONS {
        // Evaluation de la population
        let mut scored = evaluate_population(&population);

        // Tri par score décroissant, le meilleur est scored[0]
        // Le tri est fait ici et non dans evaluate_population
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let (best_program, best_score) = scored[0];

        // Critère d'arrêt : si le meilleur score est supérieur ou égal à 500, on arrête l'entrainement
        if best_score >= 500.0 {
            println!("Objectif atteint à la génération {} !", generation);
            return best_program
        }

        // Sélection des survivants
        let survivors = select_survivors(&scored);
        population = next_generation(&survivors, rng);
    }

    // Limite de générations atteinte sans atteindre 500 : réévaluer la
    // dernière population et retourner le meilleur.
    let mut scored = evaluate_population(&population);
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored[0].0
}