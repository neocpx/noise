pub mod pcg32;

pub use pcg32::Pcg32;

pub trait Rng {
    fn next_u32(&mut self) -> u32;
    fn next_f32(&mut self) -> f32;
    fn seed(&mut self, seed_state: u64, seed_sequence: u64);
    fn next_range(&mut self, min: u32, max: u32) -> u32;
    fn fill_batch_f32(&mut self, batch: [f32]);
}
