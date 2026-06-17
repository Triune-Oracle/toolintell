// TSCP-MUTATE-0001-updated.rs
// Advanced Mutation Engine & Dynamic Boundary Verifier
use std::time::Instant;
use std::env;

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        SimpleRng { state: seed }
    }
    
    fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.state >> 32) as u32
    }

    fn choose_mutation(&mut self) -> i32 {
        match self.next_u32() % 3 {
            0 => -1,
            1 => 0,
            _ => 1,
        }
    }
}

fn main() {
    // Parse dynamic iteration limits from terminal execution environment
    let args: Vec<String> = env::args().collect();
    let mut total_trials = 10000;
    if args.len() > 1 {
        if let Ok(parsed) = args[1].parse::<u32>() {
            total_trials = parsed;
        }
    }

    println!("🧬 Initializing Dynamic TSCP-MUTATE Engine [g0+1 / g1-1] ({} trials)...", total_trials);
    let start = Instant::now();
    let mut rng = SimpleRng::new(42); // Anchored seed for reproducibility

    let mut stable_mutations = 0;
    let mut detected_gap_faults = 0;

    for _ in 0..total_trials {
        let g0: i32 = (rng.next_u32() % 100) as i32 + 10;
        let delta = rng.choose_mutation();
        let g1 = g0 + delta;

        if g1 == g0 + 1 {
            stable_mutations += 1;
        } else if g1 == g0 - 1 {
            stable_mutations += 1;
        } else {
            detected_gap_faults += 1;
        }
    }

    println!("=========================================================");
    println!("📊 Advanced Mutation Execution Metrics Matrix:");
    println!("   Total Evaluated Shifts : {}", total_trials);
    println!("   Stable Transitions     : {}", stable_mutations);
    println!("   Isolated Boundary Gaps : {}", detected_gap_faults);
    println!("   Processing Runtime     : {:?}", start.elapsed());
    println!("=========================================================");
}
