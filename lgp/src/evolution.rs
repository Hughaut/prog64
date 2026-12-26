use crate::config::{POPULATION_SIZE, NB_GENERATIONS, SURVIVOR_RATIO, MUTATION_RATE};
use crate::program::Program;
use crate::evaluation::{evaluate_population};
use env::pcgrng::PCGRng;

/// Fonction de génération d'une population initiale de programmes aléatoires
/// Chaque programme est représenté par un u64 aléatoire généré par le PCGRng.
/// La taille de la population est définie par POPULATION_SIZE.
/// On retourne le vecteur de programmes générés.
pub fn initial_population(rng: &mut PCGRng) -> Vec<Program> {
    let mut population = Vec::with_capacity(POPULATION_SIZE as usize);
    for _ in 0..POPULATION_SIZE {
        let program = Program((rng.next_u32() as u64) | ((rng.next_u32() as u64) << 32));
        population.push(program);
    }
    population
}

/// Fonction de sélection des survivants après évaluation de la population
/// On prend les meilleurs programmes en fonction de leur score, le nombre de survivants est déterminé par SURVIVOR_RATIO.
/// La liste scored est supposée être triée par score décroissant avant l'appel à cette fonction.
/// On retourne un vecteur des programmes survivants.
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
pub fn mutate (program: &Program, rng: &mut PCGRng, mutation_rate: f32) -> Program {
    let mut mask : u64 = 0;

    for i in 0..64 {
        if (rng.next_u32() as f32) / (u32::MAX as f32) < mutation_rate {
            mask |= 1u64 << i;
        }
    }
    Program(program.0 ^ mask)
}
/// Fonction de génération de la prochaine génération de programmes
/// On prend les survivants et on génère de nouveaux programmes en les mutatant
/// On continue jusqu'à ce que la taille de la population soit atteinte
/// Avec le XOR mutation rate à 0.0 ne change rien et à 1.0 inverse tous les bits
pub fn next_generation(survivors: &[Program], rng : &mut PCGRng) -> Vec<Program> {
    let mut next: Vec<Program> = survivors.to_vec();

    while next.len() < POPULATION_SIZE as usize {
        let parent = &survivors[(rng.next_u32() as usize) % survivors.len()];
        next.push(mutate(parent, rng, MUTATION_RATE));
    }
    next
}

/// Fonction principale d'entrainement des programmes
/// Elle génère une population initiale, puis pour chaque génération, elle évalue la population, sélectionne les survivants et génère la prochaine génération.
/// Elle retourne le meilleur programme trouvé après NB_GENERATIONS générations ou si un programme atteint un score de 500.
pub fn train(rng: &mut PCGRng) -> Program {
    println!("Début de l'entrainement");
    let mut population = initial_population(rng);

    println!("Population initiale : {} programmes", population.len());
    println!("Paramètres : {} générations max, {} survivants, mutation {}", NB_GENERATIONS, SURVIVOR_RATIO, MUTATION_RATE);

    for generation in 1..=NB_GENERATIONS {
        // Génération d'un offset de seed unique pour cette génération pour garantir la diversité des évaluations
        let seed_offset = rng.next_u32() as u64;

        // Evaluation de la population
        let mut scored = evaluate_population(&population, seed_offset);

        // Tri par score décroissant, le meilleur est scored[0]
        // Le tri est fait ici et non dans evaluate_population
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let (best_program, best_score) = scored[0];
        println!("Score de la génération {}: {}", generation, best_score);

        // Critère d'arrêt : si le meilleur score est supérieur ou égal à 500, on arrête l'entrainement
        if best_score >= 500.0 {
            println!("Objectif atteint à la génération {} !", generation);
            return best_program
        }

        // Sélection des survivants
        let survivors = select_survivors(&scored);
        population = next_generation(&survivors, rng);
    }

    // Limite de générations atteinte sans atteindre 500 : réévaluer la dernière population et retourner le meilleur.
    let mut scored = evaluate_population(&population, 0);
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored[0].0
}

#[cfg(test)]
mod tests_evolution {
    use super::*;

    // ---------- Mutation ----------

    #[test]
    fn test_mutate_rate_0_inchange() {
        let mut rng = PCGRng::seed(1);
        let program = Program(0xDEAD_BEEF_CAFE_F00D);
        assert_eq!(mutate(&program, &mut rng, 0.0), program);
    }

    #[test]
    fn test_mutate_rate_1_tous_bits_inverses() {
        let mut rng = PCGRng::seed(1);
        let program = Program(0xDEAD_BEEF_CAFE_F00D);
        assert_eq!(mutate(&program, &mut rng, 1.0), Program(!program.0));
    }

    #[test]
    fn test_mutate_rate_0_05_modifie() {
        // rate 0.05 × 64 bits ≈ 3.2 bits en moyenne : quasi certain que le programme change, mais on ne teste pas combien.
        let mut rng = PCGRng::seed(1);
        let program = Program(0x1234);
        assert_ne!(mutate(&program, &mut rng, 0.05), program);
    }

    // ---------- Évaluation ----------

    #[test]
    fn test_evaluate_population_taille_et_contenu() {
        let pop = initial_population(&mut PCGRng::seed(1));
        let scored = evaluate_population(&pop, 0);
        assert_eq!(scored.len(), pop.len() as usize);
        for (program, _) in &scored {
            assert!(pop.contains(program));
        }
    }

    #[test]
    fn test_evaluate_programmes_identiques_meme_score() {
        // Seeds partagés : trois programmes identiques obtiennent exactement le même score (aucune part de chance résiduelle).
        let pop = vec![Program(42), Program(42), Program(42)];
        let scored = evaluate_population(&pop, 0);
        assert_eq!(scored[0].1, scored[1].1);
        assert_eq!(scored[1].1, scored[2].1);
    }

    // ---------- Sélection ----------

    #[test]
    fn test_select_survivors_prend_les_milleurs() {
        // Liste déjà triée décroissant (contrat de select_survivors)
        let scored = vec![
            (Program(1), 50.0),
            (Program(2), 30.0),
            (Program(3), 10.0),
            (Program(4), 5.0),
        ];
        let survivors = select_survivors(&scored);
        assert_eq!(survivors, vec![Program(1), Program(2)]); // 4 × 0.5 = 2
    }

    #[test]
    fn test_select_survivors_troncature_arrondie_en_dessous() {
        // 5 éléments × 0.5 = 2.5 → tronqué à 2
        let scored = vec![
            (Program(1), 10.0),
            (Program(2), 9.0),
            (Program(3), 8.0),
            (Program(4), 7.0),
            (Program(5), 6.0),
        ];
        let survivors = select_survivors(&scored);
        assert_eq!(survivors.len(), 2);
    }

    // ---------- Déterminisme ----------

    #[test]
    fn test_mutate_deterministe() {
        let program = Program(123);
        let a = mutate(&program, &mut PCGRng::seed(9), MUTATION_RATE);
        let b = mutate(&program, &mut PCGRng::seed(9), MUTATION_RATE);
        assert_eq!(a, b);
    }

    #[test]
    fn test_evaluate_population_deterministe() {
        let pop = initial_population(&mut PCGRng::seed(1));
        let a = evaluate_population(&pop, 0);
        let b = evaluate_population(&pop, 0);
        assert_eq!(a, b);
    }

    #[test]
    fn test_next_generation_deterministe() {
        let survivors = vec![Program(1), Program(2)];
        let a = next_generation(&survivors, &mut PCGRng::seed(3));
        let b = next_generation(&survivors, &mut PCGRng::seed(3));
        assert_eq!(a, b);
    }
}