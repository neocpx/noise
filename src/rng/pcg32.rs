use wide::f32x4;

pub struct Pcg32 {
    state: u64,
    multiplier: u64,
    constant: u64,
}

const PCG32_MULTIPLIER: u64 = 6364136223846793005;
const PCG32_CONSTANT: u64 = 1442695040888963407;

impl Pcg32 {
    pub fn new(state: u64) -> Self {
        Self {
            state,
            multiplier: PCG32_MULTIPLIER,
            constant: PCG32_CONSTANT,
        }
    }

    pub fn seed(&mut self, seed_state: u64, seed_sequence: u64) {
        self.state = 0;
        self.constant = (seed_sequence << 1) | 1;
        self.next_u32();
        self.state = self.state.wrapping_add(seed_state);
        self.next_u32();
    }
    pub fn next_u32(&mut self) -> u32 {
        let prev_state = self.state;
        self.state = prev_state
            .wrapping_mul(self.multiplier)
            .wrapping_add(self.constant);

        let xorshifted = ((prev_state >> 18) ^ prev_state) >> 27;
        let rot = (prev_state >> 59) as u32;

        (xorshifted as u32).rotate_right(rot)
    }

    pub fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / (u32::MAX as f32 + 1.0)
    }

    pub fn next_range(&mut self, min: u32, max: u32) -> u32 {
        min + (self.next_u32() % (max - min + 1))
    }

    fn fill_batch_u32(&mut self, batch: &mut [u32]) {
        for it in batch.iter_mut() {
            *it = self.next_u32()
        }
    }

    pub fn fill_batch_f32(&mut self, batch: &mut [f32]) {
        let mut u32_batch = vec![0u32; batch.len()];
        self.fill_batch_u32(&mut u32_batch);

        let chunks = batch.len() / 4;
        for i in 0..chunks {
            let start_idx = i * 4;
            let end_idx = start_idx + 4;

            let u32_chunk = &u32_batch[start_idx..end_idx];
            let f32x4_chunk = f32x4::new([
                u32_chunk[0] as f32,
                u32_chunk[1] as f32,
                u32_chunk[2] as f32,
                u32_chunk[3] as f32,
            ]);
            let normalized = f32x4_chunk / f32x4::splat(u32::MAX as f32 + 1.0);

            let values = normalized.to_array();
            batch[start_idx] = values[0];
            batch[start_idx + 1] = values[1];
            batch[start_idx + 2] = values[2];
            batch[start_idx + 3] = values[3];
        }
        for i in (chunks * 4)..batch.len() {
            batch[i] = u32_batch[i] as f32 / (u32::MAX as f32 + 1.0);
        }
    }
}

impl Default for Pcg32 {
    fn default() -> Self {
        self::Pcg32::new(0xcafef00dd15ea5e5)
    }
}
