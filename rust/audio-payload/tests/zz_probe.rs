use loom_audio_payload::{Limits, decode_file, open_file};
use std::process::Command;

fn ffmpeg(args: &[&str]) -> Option<Vec<u8>> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-nostdin", "-y"])
        .args(args)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

#[test]
fn probe() {
    let dir = std::env::temp_dir().join(format!("x-audio-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let kinds: &[(&str, &str, bool)] = &[
        ("wav", "pcm_u8", true), ("wav", "pcm_s16le", true), ("wav", "pcm_s24le", true),
        ("wav", "pcm_s32le", true), ("wav", "pcm_f32le", true), ("wav", "pcm_f64le", true),
        ("wav", "pcm_alaw", true), ("wav", "pcm_mulaw", true),
        ("aiff", "pcm_s8", true), ("aiff", "pcm_s16be", true), ("aiff", "pcm_s24be", true),
        ("aiff", "pcm_s32be", true), ("aiff", "pcm_f32be", true), ("aiff", "pcm_f64be", true),
        ("caf", "pcm_s16le", true), ("caf", "pcm_s24be", true), ("caf", "pcm_f32le", true),
        ("caf", "pcm_alaw", true), ("caf", "pcm_mulaw", true), ("caf", "alac", true),
        ("flac", "flac", true), ("m4a", "alac", true), ("m4a", "aac", false),
        ("aac", "aac", false), ("mp3", "libmp3lame", false), ("ogg", "libvorbis", false),
    ];
    if ffmpeg(&["-version"]).is_none() {
        let done = Command::new("sh").args(["-c", "sudo apt-get update -qq && sudo apt-get install -y -qq ffmpeg"]).status();
        assert!(done.is_ok_and(|s| s.success()));
    }
    let mut bad = Vec::new();
    let mut count = 0;
    for &(ext, codec, exact) in kinds {
        for channels in [1, 2, 6] {
            for rate in [8000, 11025, 22050, 44100, 48000, 96000] {
                for frames in [1, 2, 3, 575, 576, 1151, 1153, 4097, 30001] {
                    let path = dir.join(format!("{codec}-{channels}-{rate}-{frames}.{ext}"));
                    let path = path.to_str().unwrap();
                    let source = format!(
                        "aevalsrc=exprs={}:s={rate}:n=1",
                        (0..channels)
                            .map(|c| format!("0.6*sin(2*PI*{}*t)", 200 + 130 * c))
                            .collect::<Vec<_>>()
                            .join("|")
                    );
                    let trim = format!("atrim=end_sample={frames}");
                    if ffmpeg(&["-f", "lavfi", "-i", &source, "-af", &trim, "-c:a", codec, path]).is_none() {
                        continue;
                    }
                    let Some(raw) = ffmpeg(&["-i", path, "-f", "f32le", "-c:a", "pcm_f32le", "-"]) else {
                        continue;
                    };
                    let want: Vec<f32> = raw.chunks_exact(4).map(|w| f32::from_le_bytes(w.try_into().unwrap())).collect();
                    let input = std::fs::read(path).unwrap();
                    let _ = std::fs::remove_file(path);
                    count += 1;
                    let name = format!("{ext} {codec} ch{channels} r{rate} n{frames}");
                    match decode_file(&input, Limits::STANDARD) {
                        Err(e) => {
                            if channels <= 2 && rate <= 48000 {
                                bad.push(format!("{name}: {e:?} (ffmpeg {} samples)", want.len()));
                            }
                        }
                        Ok(p) => {
                            let diff = p.samples.iter().zip(&want).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
                            let allowed = if exact { 1e-6 } else { 0.05 };
                            if p.samples.len() != want.len() || diff > allowed || p.rate != rate as i64 {
                                bad.push(format!("{name}: len {} want {} diff {diff} rate {}", p.samples.len(), want.len(), p.rate));
                            }
                            match open_file(&input, Limits::STANDARD) {
                                Ok(sound) => {
                                    let mut out = vec![0.0; sound.frames() * sound.channels()];
                                    match sound.read(&input, &mut out) {
                                        Ok(n) if out[..n * sound.channels()] == p.samples[..] => {}
                                        other => bad.push(format!("{name}: open/read differs {other:?}")),
                                    }
                                }
                                Err(e) => bad.push(format!("{name}: open {e:?}")),
                            }
                        }
                    }
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("ran {count} bad {}", bad.len());
    for line in &bad {
        println!("BAD {line}");
    }
}
