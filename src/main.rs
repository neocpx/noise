use noise::{AudioChannel, SampleBuffer, WhiteNoiseGenerator};

use std::fs::File;
use std::io::{Result, Write};

pub fn write_wav(filename: &str, sample_buffer: &SampleBuffer) -> Result<()> {
    let mut file = File::create(filename)?;

    let channels = match sample_buffer.channel {
        AudioChannel::MONO => 1u16,
        AudioChannel::STEREO => 2u16,
    };

    let sample_rate = sample_buffer.sampling_rate;
    let bits_per_sample = 16u16;
    let byte_rate = sample_rate * channels as u32 * (bits_per_sample as u32 / 8);
    let block_align = channels * (bits_per_sample / 8);
    let data_size = sample_buffer.data.len() * 2;
    let file_size = 36 + data_size;

    file.write_all(b"RIFF")?;
    file.write_all(&(file_size as u32).to_le_bytes())?;
    file.write_all(b"WAVE")?;

    file.write_all(b"fmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&channels.to_le_bytes())?;
    file.write_all(&sample_rate.to_le_bytes())?;
    file.write_all(&byte_rate.to_le_bytes())?;
    file.write_all(&block_align.to_le_bytes())?;
    file.write_all(&bits_per_sample.to_le_bytes())?;

    file.write_all(b"data")?;
    file.write_all(&(data_size as u32).to_le_bytes())?;

    for sample in &sample_buffer.data {
        let clamped = sample.max(-1.0).min(1.0);
        let pcm_sample = (clamped * 32767.0) as i16;
        file.write_all(&pcm_sample.to_le_bytes())?;
    }

    Ok(())
}

fn main() {
    println!("White Noise Generator Demo");

    let mut mono_generator = WhiteNoiseGenerator::new(Some(44100), Some(AudioChannel::MONO), None);
    let mut stereo_generator =
        WhiteNoiseGenerator::new(Some(48000), Some(AudioChannel::STEREO), None);

    println!("Generating mono white noise...");
    let mono_buffer = mono_generator.create_noise_buffer(60.0);
    match write_wav("output/mono_noise.wav", &mono_buffer) {
        Ok(()) => println!(
            "✅ Saved mono_noise.wav ({:.1}s, {} samples)",
            mono_buffer.duration(),
            mono_buffer.data.len()
        ),
        Err(e) => println!("Error saving mono file: {}", e),
    }

    println!("Generating stereo white noise...");
    let stereo_buffer = stereo_generator.create_noise_buffer(60.0);
    match write_wav("output/stereo_noise.wav", &stereo_buffer) {
        Ok(()) => println!(
            "✅ Saved stereo_noise.wav ({:.1}s, {} samples)",
            stereo_buffer.duration(),
            stereo_buffer.data.len()
        ),
        Err(e) => println!("Error saving stereo file: {}", e),
    }

    println!("\nFiles saved! You can play them with any audio player.");
}
