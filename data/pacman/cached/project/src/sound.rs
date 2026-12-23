use sdl2::mixer::{Channel, InitConfig, OpenAudioDevice};
use sdl2::mixer::Chunk;
use std::collections::HashMap;

pub struct SoundManager {
    chunks: HashMap<String, Chunk>,
    _context: sdl2::mixer::MixerContext,
}

impl SoundManager {
    pub fn new() -> Result<Self, String> {
        let _context = sdl2::mixer::init(InitConfig::MixAudio(
            sdl2::mixer::DEFAULT_FREQUENCY,
            sdl2::mixer::DEFAULT_FORMAT,
            sdl2::mixer::DEFAULT_CHANNELS,
        ))
        .map_err(|e| format!("Mixer init failed: {:?}", e))?;

        sdl2::mixer::open_audio(
            sdl2::mixer::DEFAULT_FREQUENCY,
            sdl2::mixer::DEFAULT_FORMAT,
            sdl2::mixer::DEFAULT_CHANNELS,
            4096,
        ).map_err(|e| format!("Audio open failed: {:?}", e))?;

        let mut chunks = HashMap::new();

        // Generate sound effects procedurally
        chunks.insert("chomp".to_string(), Self::generate_chomp());
        chunks.insert("eat_ghost".to_string(), Self::generate_eat_ghost());
        chunks.insert("eat_fruit".to_string(), Self::generate_eat_fruit());
        chunks.insert("death".to_string(), Self::generate_death());
        chunks.insert("extra_life".to_string(), Self::generate_extra_life());
        chunks.insert("siren".to_string(), Self::generate_siren());

        Ok(SoundManager { chunks, _context })
    }

    fn generate_chomp() -> Chunk {
        // Short chomp sound - alternating frequency
        let sample_rate = 22050u32;
        let duration = 0.08f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let freq = 400.0 + 200.0 * (t * 20.0).sin();
            let envelope = 1.0 - (i as f64 / num_samples as f64);
            let sample = (t * freq * 2.0 * std::f64::consts::PI).sin() * envelope * 8000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn generate_eat_ghost() -> Chunk {
        let sample_rate = 22050u32;
        let duration = 0.5f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let freq = 200.0 + 600.0 * (t / duration);
            let envelope = 1.0 - (i as f64 / num_samples as f64);
            let sample = (t * freq * 2.0 * std::f64::consts::PI).sin() * envelope * 6000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn generate_eat_fruit() -> Chunk {
        let sample_rate = 22050u32;
        let duration = 0.3f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let freq = 600.0 + 400.0 * (t * 10.0).sin();
            let envelope = 1.0 - (i as f64 / num_samples as f64);
            let sample = (t * freq * 2.0 * std::f64::consts::PI).sin() * envelope * 5000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn generate_death() -> Chunk {
        let sample_rate = 22050u32;
        let duration = 1.2f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let progress = i as f64 / num_samples as f64;
            let freq = 800.0 - 600.0 * progress;
            let wobble = (t * 30.0).sin() * 50.0;
            let envelope = 1.0 - progress * 0.8;
            let sample = ((t * (freq + wobble)) * 2.0 * std::f64::consts::PI).sin() * envelope * 7000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn generate_extra_life() -> Chunk {
        let sample_rate = 22050u32;
        let duration = 0.8f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let note_idx = (t * 8.0) as usize;
            let notes = [523.0, 659.0, 784.0, 1047.0, 784.0, 659.0, 523.0, 659.0];
            let freq = notes[note_idx % notes.len()];
            let envelope = 1.0 - (i as f64 / num_samples as f64) * 0.5;
            let sample = (t * freq * 2.0 * std::f64::consts::PI).sin() * envelope * 5000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn generate_siren() -> Chunk {
        let sample_rate = 22050u32;
        let duration = 1.0f64;
        let num_samples = (sample_rate as f64 * duration) as usize;
        let mut samples: Vec<i16> = Vec::with_capacity(num_samples);

        for i in 0..num_samples {
            let t = i as f64 / sample_rate as f64;
            let freq = 100.0 + 50.0 * (t * 3.0).sin();
            let envelope = 0.3;
            let sample = (t * freq * 2.0 * std::f64::consts::PI).sin() * envelope * 3000.0;
            samples.push(sample as i16);
        }

        Self::create_chunk(&samples, sample_rate)
    }

    fn create_chunk(samples: &[i16], sample_rate: u32) -> Chunk {
        let mut data: Vec<u8> = Vec::with_capacity(samples.len() * 2);
        for &s in samples {
            data.extend_from_slice(&s.to_le_bytes());
        }
        Chunk::new(data)
    }

    pub fn play(&self, name: &str) {
        if let Some(chunk) = self.chunks.get(name) {
            let _ = sdl2::mixer::Channel(0).play(chunk, sdl2::mixer::CHANNELS_ALL, 0);
        }
    }

    pub fn play_channel(&self, name: &str, channel: u8) {
        if let Some(chunk) = self.chunks.get(name) {
            let _ = sdl2::mixer::Channel(channel).play(chunk, 0, -1);
        }
    }

    pub fn stop_channel(&self, channel: u8) {
        sdl2::mixer::Channel(channel).halt();
    }

    pub fn stop_all(&self) {
        sdl2::mixer::Channel::all().halt();
    }
}
