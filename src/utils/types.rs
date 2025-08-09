#[derive(Copy, Clone)]
pub enum AudioChannel {
    MONO,
    STEREO,
}
pub struct SampleBuffer {
    pub data: Vec<f32>,
    pub sampling_rate: u32,
    pub channel: AudioChannel,
}

impl SampleBuffer {
    pub fn new(data: Vec<f32>, sampling_rate: u32, channel: Option<AudioChannel>) -> Self {
        Self {
            data,
            sampling_rate,
            channel: channel.unwrap_or(AudioChannel::MONO),
        }
    }

    pub fn duration(&self) -> f32 {
        let samples_per_channel = match self.channel {
            AudioChannel::MONO => self.data.len(),
            AudioChannel::STEREO => self.data.len() / 2,
        };

        samples_per_channel as f32 / self.sampling_rate as f32
    }
}
