use std::io::Cursor;

#[derive(Debug)]
pub struct Window {
    pub start_s: f64,
    pub start_frame: u64,
    pub value: f64,
}
#[derive(Debug)]
pub struct Measurement {
    pub frames: u64,
    pub rate: u32,
    pub length_s: f64,
    pub swell: Vec<Window>,
}

pub fn measure(bytes: &[u8]) -> Result<Measurement, String> {
    let mut wav = hound::WavReader::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let spec = wav.spec();
    if spec.channels == 0 || spec.sample_rate < 20 {
        return Err("invalid WAV rate or channels".into());
    }
    let samples: Vec<f64> = match spec.sample_format {
        hound::SampleFormat::Int if (1..=32).contains(&spec.bits_per_sample) => {
            let scale = 2f64.powi(i32::from(spec.bits_per_sample) - 1);
            wav.samples::<i32>()
                .map(|v| v.map(|x| f64::from(x) / scale).map_err(|e| e.to_string()))
                .collect::<Result<_, _>>()?
        }
        hound::SampleFormat::Float if spec.bits_per_sample == 32 => wav
            .samples::<f32>()
            .map(|v| v.map(f64::from).map_err(|e| e.to_string()))
            .collect::<Result<_, _>>()?,
        _ => return Err("unsupported WAV sample format".into()),
    };
    let channels = usize::from(spec.channels);
    if samples.is_empty()
        || !samples.len().is_multiple_of(channels)
        || samples.iter().any(|v| !v.is_finite() || v.abs() > 1.0)
    {
        return Err("invalid WAV samples".into());
    }
    let frames = samples.len() / channels;
    let mut swell = Vec::new();
    let mut start = 0usize;
    let mut n = 1u64;
    while start < frames {
        let end = (((n * u64::from(spec.sample_rate)) / 20) as usize).min(frames);
        if end <= start {
            return Err("invalid window".into());
        }
        let slice = &samples[start * channels..end * channels];
        let value = (slice.iter().map(|x| x * x).sum::<f64>() / slice.len() as f64).sqrt();
        swell.push(Window {
            start_s: start as f64 / f64::from(spec.sample_rate),
            start_frame: start as u64,
            value,
        });
        start = end;
        n += 1;
    }
    Ok(Measurement {
        frames: frames as u64,
        rate: spec.sample_rate,
        length_s: frames as f64 / f64::from(spec.sample_rate),
        swell,
    })
}
