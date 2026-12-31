use song_map::measurement::measure;

fn stereo_wav(samples: &[[i16; 2]], rate: u32) -> Vec<u8> {
    let mut wav = Vec::new();
    let len = (samples.len() * 4) as u32;
    wav.extend(b"RIFF");
    wav.extend((36 + len).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(rate.to_le_bytes());
    wav.extend((rate * 4).to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(len.to_le_bytes());
    for frame in samples {
        for sample in frame {
            wav.extend(sample.to_le_bytes());
        }
    }
    wav
}

#[test]
fn stereo_windows_include_partial_tail_and_use_all_channels() {
    let samples = [[16384, -16384], [0, 0], [8192, 8192]];
    let m = measure(&stereo_wav(&samples, 40)).unwrap();
    assert_eq!(m.frames, 3);
    assert_eq!(m.rate, 40);
    assert!((m.length_s - 0.075).abs() < 1e-12);
    assert_eq!(m.swell.len(), 2);
    assert!((m.swell[0].value - (0.125_f64).sqrt()).abs() < 1e-12);
    assert!((m.swell[1].value - 0.25).abs() < 1e-12);
    assert!((m.swell[1].start_s - 0.05).abs() < 1e-12);
}

#[test]
fn invalid_audio_is_rejected() {
    assert!(measure(b"not a wave").is_err());
}

#[test]
fn impulses_rest_and_tail_match_an_independent_rms() {
    let mut frames = vec![[0i16, 0i16]; 205];
    frames[50] = [i16::MIN, 16384];
    frames[103] = [8192, 0];
    frames[204] = [0, -16384];
    let result = measure(&stereo_wav(&frames, 1000)).unwrap();
    assert_eq!(result.frames, 205);
    assert_eq!(result.swell.len(), 5);
    for (i, window) in result.swell.iter().enumerate() {
        let chunk = &frames[i * 50..((i + 1) * 50).min(frames.len())];
        let independent = (chunk
            .iter()
            .flat_map(|f| f.iter())
            .map(|&v| (f64::from(v) / 32768.0).powi(2))
            .sum::<f64>()
            / (chunk.len() * 2) as f64)
            .sqrt();
        assert!((window.value - independent).abs() < 1e-12);
    }
    assert_eq!(result.swell[0].value, 0.0);
    assert_eq!(result.swell[3].value, 0.0);
}

#[test]
fn actual_integer_and_float_formats_are_normalized() {
    for bits in [8, 24, 32] {
        let mut bytes = std::io::Cursor::new(Vec::new());
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 1000,
            bits_per_sample: bits,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
        let half = 1_i32 << (bits - 2);
        for _ in 0..50 {
            writer.write_sample(half).unwrap();
        }
        writer.finalize().unwrap();
        let measured = measure(bytes.get_ref()).unwrap();
        assert!((measured.swell[0].value - 0.5).abs() < 1e-12, "{bits}");
    }
    let mut bytes = std::io::Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 1000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for _ in 0..50 {
        writer.write_sample(0.25f32).unwrap();
    }
    writer.finalize().unwrap();
    assert!((measure(bytes.get_ref()).unwrap().swell[0].value - 0.25).abs() < 1e-12);
}
