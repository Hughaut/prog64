use prog64::config::{BASE_SEED};
use env::{cartpole::CartPole, pcgrng::PCGRng};
use prog64::evaluation::{evaluate_program};
use prog64::evolution::{train};

fn main() {
    let seed = 1;
    let mut rng = PCGRng::seed(seed);

    let best = train(&mut rng);

    println!("Meilleur programme : {:064b}", best.0);

    // Score de contrôle du meilleur programme, sur un épisode neuf

    
    let mut env = CartPole::default();
    let mut eval_rng = PCGRng::seed(BASE_SEED);
    let score = evaluate_program(&best, &mut env, &mut eval_rng);
    println!("Score de vérification : {}", score);
    /*
    loop {
        let action = (rng.next_u32() % 4) as f32;
        let (_, reward, done) = env.step(action, &mut rng);

        total_reward += reward;
        if done {
            break;
        }
    }

    println!("Total reward: {}", total_reward)*/
}
