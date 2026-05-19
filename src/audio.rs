use crate::morse::morse_code;
use std::{
    fs,
    io::{Cursor, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

const SAMPLE_RATE: u32 = 44_100;
const FREQUENCY: f64 = 600.0;
const DOT_DURATION: f64 = 0.08;
const DASH_DURATION: f64 = 0.24;
const SYMBOL_GAP: f64 = 0.08;
const LETTER_GAP: f64 = 0.24;

#[derive(Default)]
pub struct MorsePlayer {
    wav: Vec<u8>,
    child: Arc<Mutex<Option<Child>>>,
}

impl MorsePlayer {
    pub fn play(&mut self, word: &str, volume: f64) {
        self.stop();
        self.wav = generate_morse_wav(word, volume);
        self.replay();
    }

    pub fn replay(&self) {
        if self.wav.is_empty() {
            return;
        }
        let wav = self.wav.clone();
        let child_slot = Arc::clone(&self.child);
        thread::spawn(move || {
            let _ = play_wav_bytes(&wav, child_slot);
        });
    }

    pub fn stop(&self) {
        if let Ok(mut child) = self.child.lock()
            && let Some(mut process) = child.take()
        {
            let _ = process.kill();
            let _ = process.wait();
        }
    }
}

pub fn generate_morse_wav(word: &str, volume: f64) -> Vec<u8> {
    let letters = word
        .chars()
        .filter_map(|ch| morse_code(ch).map(|code| code.to_string()))
        .collect::<Vec<_>>();
    if letters.is_empty() {
        return Vec::new();
    }

    let mut samples = Vec::new();
    for (letter_idx, code) in letters.iter().enumerate() {
        for (symbol_idx, symbol) in code.chars().enumerate() {
            append_tone(
                &mut samples,
                if symbol == '.' {
                    DOT_DURATION
                } else {
                    DASH_DURATION
                },
                FREQUENCY,
            );
            if symbol_idx + 1 < code.len() {
                append_tone(&mut samples, SYMBOL_GAP, 0.0);
            }
        }
        if letter_idx + 1 < letters.len() {
            append_tone(&mut samples, LETTER_GAP, 0.0);
        }
    }

    let volume = volume.clamp(0.0, 1.0);
    if volume != 1.0 {
        for sample in &mut samples {
            *sample = (*sample as f64 * volume) as i16;
        }
    }
    wav_bytes(&samples)
}

fn append_tone(samples: &mut Vec<i16>, duration: f64, freq: f64) {
    let n = (SAMPLE_RATE as f64 * duration) as usize;
    let fade = ((SAMPLE_RATE as f64 * 0.005) as usize).min(n / 4);
    for i in 0..n {
        let mut s = if freq == 0.0 {
            0.0
        } else {
            (2.0 * std::f64::consts::PI * freq * i as f64 / SAMPLE_RATE as f64).sin()
        };
        if freq != 0.0 && fade > 0 {
            if i < fade {
                s *= i as f64 / fade as f64;
            } else if i >= n - fade {
                s *= (n - i) as f64 / fade as f64;
            }
        }
        samples.push((s * i16::MAX as f64) as i16);
    }
}

fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Cursor::new(Vec::with_capacity(44 + data_len as usize));
    out.write_all(b"RIFF").unwrap();
    out.write_all(&(36 + data_len).to_le_bytes()).unwrap();
    out.write_all(b"WAVEfmt ").unwrap();
    out.write_all(&16u32.to_le_bytes()).unwrap();
    out.write_all(&1u16.to_le_bytes()).unwrap();
    out.write_all(&1u16.to_le_bytes()).unwrap();
    out.write_all(&SAMPLE_RATE.to_le_bytes()).unwrap();
    out.write_all(&(SAMPLE_RATE * 2).to_le_bytes()).unwrap();
    out.write_all(&2u16.to_le_bytes()).unwrap();
    out.write_all(&16u16.to_le_bytes()).unwrap();
    out.write_all(b"data").unwrap();
    out.write_all(&data_len.to_le_bytes()).unwrap();
    for sample in samples {
        out.write_all(&sample.to_le_bytes()).unwrap();
    }
    out.into_inner()
}

fn play_wav_bytes(wav: &[u8], child_slot: Arc<Mutex<Option<Child>>>) -> anyhow::Result<()> {
    let path = temp_wav_path();
    fs::write(&path, wav)?;
    let child = playback_command(&path)?;
    if let Ok(mut slot) = child_slot.lock() {
        *slot = Some(child);
    }
    if let Ok(mut slot) = child_slot.lock()
        && let Some(mut running) = slot.take()
    {
        let _ = running.wait();
    }
    let _ = fs::remove_file(path);
    Ok(())
}

fn playback_command(path: &PathBuf) -> anyhow::Result<Child> {
    #[cfg(target_os = "windows")]
    {
        let escaped = path.display().to_string().replace('\'', "''");
        return Ok(Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(New-Object Media.SoundPlayer '{}').PlaySync()", escaped),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?);
    }
    #[cfg(target_os = "macos")]
    {
        Ok(Command::new("afplay")
            .arg(path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for cmd in [
            ["aplay", "-q"].as_slice(),
            ["paplay"].as_slice(),
            ["pw-play"].as_slice(),
            ["ffplay", "-nodisp", "-autoexit", "-loglevel", "quiet"].as_slice(),
        ] {
            if command_exists(cmd[0]) {
                let mut command = Command::new(cmd[0]);
                command.args(&cmd[1..]).arg(path);
                return Ok(command
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?);
            }
        }
        anyhow::bail!("no audio playback command found")
    }
}

fn temp_wav_path() -> PathBuf {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    std::env::temp_dir().join(format!("borse-{millis}.wav"))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn command_exists(name: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {name}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest;

    #[test]
    fn generates_wav() {
        let wav = generate_morse_wav("sos", 0.5);
        assert!(wav.starts_with(b"RIFF"));
        assert!(wav.len() > 44);
    }

    #[test]
    fn sos_wav_matches_python() {
        let wav = generate_morse_wav("SOS", 0.5);
        assert_eq!(wav.len(), 190_556);
        assert_eq!(
            hex::encode(&wav[..44]),
            "5249464654e8020057415645666d7420100000000100010044ac000088580100020010006461746130e80200"
        );
        assert_eq!(
            format!("{:x}", sha2::Sha256::digest(&wav)),
            "dec494f5bc0eb353feee6527d1bbf48f24a595b07f7b12a45c5a0d904f93cfa0"
        );
    }
}
