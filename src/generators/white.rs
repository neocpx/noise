use crate::{
    types::{AudioChannel, SampleBuffer},
    Pcg32,
};

pub struct WhiteNoiseGenerator {
    pub sampling_rate: u32,
    pub channel: AudioChannel,
    pub rng: Pcg32,
}

impl WhiteNoiseGenerator {
    pub fn new(
        sampling_rate: Option<u32>,
        channel: Option<AudioChannel>,
        rng: Option<Pcg32>,
    ) -> Self {
        Self {
            sampling_rate: sampling_rate.unwrap_or(48000),
            channel: channel.unwrap_or(AudioChannel::MONO),
            rng: rng.unwrap_or(Pcg32::default()),
        }
    }

    fn generate_sample(&mut self) -> f32 {
        self.rng.next_f32() * 2.0 - 1.0
    }
    fn generate_buffer(&mut self, buffer: &mut [f32]) {
        self.rng.fill_batch_f32(buffer);
        for it in buffer.iter_mut() {
            *it = *it * 2.0 - 1.0;
        }
    }
    pub fn create_noise_buffer(&mut self, duration_seconds: f32) -> SampleBuffer {
        let samples_needed = match self.channel {
            AudioChannel::MONO => (duration_seconds * self.sampling_rate as f32) as usize,
            AudioChannel::STEREO => (duration_seconds * self.sampling_rate as f32) as usize * 2,
        };

        let mut data = vec![0.0; samples_needed];
        self.generate_buffer(&mut data);

        SampleBuffer::new(data.to_vec(), self.sampling_rate, Some(self.channel))
    }
}

