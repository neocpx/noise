pub mod white;

pub use white::WhiteNoiseGenerator;

pub trait NoiseGenerator {
    fn generate_sample(&mut self) -> f32;
    fn generate_buffer(&mut self, buffer: &mut [f32]);
}
