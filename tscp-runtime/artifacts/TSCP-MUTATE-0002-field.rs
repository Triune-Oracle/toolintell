// TSCP-MUTATE-0002-field.rs
// Field-Theoretic Mutation Engine & Modular Boundary Verifier with Polynomial Invariants
use std::time::Instant;
use std::env;

// Baby Bear Prime Modulus: p = 2^31 - 2^27 + 1 = 0x78000001
const P: u32 = 0x78000001;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct BabyBear {
    value: u32,
}

impl BabyBear {
    #[inline]
    fn new(val: u32) -> Self {
        Self { value: val % P }
    }

    #[inline]
    fn add(self, other: Self) -> Self {
        let sum = self.value as u64 + other.value as u64;
        Self {
            value: (if sum >= P as u64 { sum - P as u64 } else { sum }) as u32,
        }
    }

    #[inline]
    fn sub(self, other: Self) -> Self {
        Self {
            value: if self.value >= other.value {
                self.value - other.value
            } else {
                P - (other.value - self.value)
            },
        }
    }

    #[inline]
    fn mul(self, other: Self) -> Self {
        let product = self.value as u64 * other.value as u64;
        Self {
            value: (product % P as u64) as u32,
        }
    }
}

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
    let args: Vec<String> = env::args().collect();
    let mut total_trials = 10000;
    if args.len() > 1 {
        if let Ok(parsed) = args[1].parse::<u32>() {
            total_trials = parsed;
        }
    }

    println!("🧬 Activating Algebraic TSCP-MUTATE Field Engine over F_p ({} trials)...", total_trials);
    let start = Instant::now();
    let mut rng = SimpleRng::new(42);

    let mut stable_mutations = 0;
    let mut detected_gap_faults = 0;
    let mut verified_polynomial_gates = 0;

    let one = BabyBear::new(1);

    for _ in 0..total_trials {
        let g0 = BabyBear::new((rng.next_u32() % 1000) + 10);
        let delta = rng.choose_mutation();

        let g1 = match delta {
            1 => g0.add(one),
            -1 => g0.sub(one),
            _ => g0,
        };

        // 1. Linear Transition Evaluation
        let is_stable = if g1 == g0.add(one) {
            stable_mutations += 1;
            true
        } else if g1 == g0.sub(one) {
            stable_mutations += 1;
            true
        } else {
            detected_gap_faults += 1;
            false
        };

        // 2. Non-Linear Polynomial AIR Gate Verification
        // Exercises the mul primitive by checking: (g1 - g0) * (g1 - g0) == 1 for valid mutations, 0 for gaps
        let diff = g1.sub(g0);
        let square = diff.mul(diff);
        
        if (is_stable && square == one) || (!is_stable && square == BabyBear::new(0)) {
            verified_polynomial_gates += 1;
        }
    }

    println!("=========================================================");
    println!("📊 F_p Baby Bear Field Execution Metrics Matrix:");
    println!("   Total Evaluated Shifts : {}", total_trials);
    println!("   Stable Field Steps     : {}", stable_mutations);
    println!("   Isolated Field Gaps    : {}", detected_gap_faults);
    println!("   Verified AIR Gates     : {}", verified_polynomial_gates);
    println!("   Field Engine Runtime   : {:?}", start.elapsed());
    println!("=========================================================");
}
