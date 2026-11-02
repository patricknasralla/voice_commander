//! Throwaway spike for ticket 01. Not production code.

mod asr;
mod mic;
mod portal;
mod typer;

use std::{
    io::BufRead,
    path::{Path, PathBuf},
    time::Instant,
};

use anyhow::{Result, bail};
use futures_util::StreamExt;

use crate::{mic::Mic, portal::Key, typer::Typer};

const USAGE: &str = "usage:
  spike portal [trigger]                      print press/release events from the GlobalShortcuts portal
  spike record <out.wav>                      record from the mic until Enter
  spike eval <cpu|cuda> <hotwords|-> <wav_dir> <model_dir>...
                                              transcribe every wav (ref: same name .txt), print latency + WER
  spike dictate <model_dir> [cpu|cuda] [hotwords]
                                              hold F19: record; release: transcribe and type";

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["portal", rest @ ..] => portal_events(rest.first().copied().unwrap_or("F19")).await,
        ["record", out] => record(out).await,
        ["eval", provider, hotwords, wav_dir, models @ ..] if !models.is_empty() => {
            let hotwords = (*hotwords != "-").then_some(*hotwords);
            for m in models {
                eval(Path::new(m), provider, hotwords, Path::new(wav_dir))?;
            }
            Ok(())
        }
        ["dictate", model, rest @ ..] => {
            dictate(Path::new(model), rest.first().copied().unwrap_or("cpu"), rest.get(1).copied()).await
        }
        _ => bail!("{USAGE}"),
    }
}

async fn portal_events(trigger: &str) -> Result<()> {
    let (_portal, _session, mut keys) = portal::listen(trigger).await?;
    let start = Instant::now();
    while let Some(k) = keys.next().await {
        let what = match k {
            Key::Press => "Activated",
            Key::Release => "Deactivated",
        };
        println!("{:>9.3}s {what}", start.elapsed().as_secs_f64());
    }
    Ok(())
}

async fn record(out: &str) -> Result<()> {
    let mic = Mic::start()?;
    eprintln!("recording... press Enter to stop");
    tokio::task::spawn_blocking(|| std::io::stdin().lock().lines().next()).await?;
    let samples = mic.stop().await?;
    sherpa_onnx::write(out, &samples, mic::SAMPLE_RATE);
    eprintln!("{:.1}s -> {out}", samples.len() as f64 / mic::SAMPLE_RATE as f64);
    Ok(())
}

fn eval(model: &Path, provider: &str, hotwords: Option<&str>, wav_dir: &Path) -> Result<()> {
    let t = Instant::now();
    let r = asr::load(model, provider, hotwords)?;
    let load_s = t.elapsed().as_secs_f64();

    let mut wavs: Vec<PathBuf> = std::fs::read_dir(wav_dir)?
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wav"))
        .collect();
    wavs.sort();
    // Warm-up: first decode pays for kernel/graph initialisation.
    if let Some(w) = wavs.first() {
        asr::transcribe(&r, sherpa_onnx::Wave::read(&w.to_string_lossy()).unwrap().samples());
    }

    println!("== {} [{provider}] hotwords={} load={load_s:.1}s", model.display(), hotwords.is_some());
    let (mut errs, mut words, mut audio_s, mut decode_s) = (0, 0, 0.0, 0.0);
    for w in &wavs {
        let wave = sherpa_onnx::Wave::read(&w.to_string_lossy()).unwrap();
        assert_eq!(wave.sample_rate(), mic::SAMPLE_RATE);
        let dur = wave.num_samples() as f64 / mic::SAMPLE_RATE as f64;
        let t = Instant::now();
        let text = asr::transcribe(&r, wave.samples());
        let dt = t.elapsed().as_secs_f64();
        audio_s += dur;
        decode_s += dt;
        let name = w.file_stem().unwrap().to_string_lossy();
        match std::fs::read_to_string(w.with_extension("txt")) {
            Ok(reference) => {
                let (e, n) = word_errors(&reference, &text);
                errs += e;
                words += n;
                println!("{name} {dur:5.1}s {dt:6.3}s err={e}/{n} | {text}");
            }
            Err(_) => println!("{name} {dur:5.1}s {dt:6.3}s | {text}"),
        }
    }
    println!(
        "-- WER {:.2}% ({errs}/{words})  RTF {:.4}  ~{:.3}s per 10s audio\n",
        100.0 * errs as f64 / words.max(1) as f64,
        decode_s / audio_s,
        10.0 * decode_s / audio_s
    );
    Ok(())
}

/// Word-level Levenshtein distance after lowercasing and stripping punctuation; returns (errors, ref words).
fn word_errors(reference: &str, hypothesis: &str) -> (usize, usize) {
    let norm = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split_whitespace()
            .map(|w| w.chars().filter(|c| c.is_alphanumeric() || *c == '\'').collect::<String>())
            .filter(|w| !w.is_empty())
            .collect()
    };
    let (r, h) = (norm(reference), norm(hypothesis));
    let mut prev: Vec<usize> = (0..=h.len()).collect();
    for (i, rw) in r.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, hw) in h.iter().enumerate() {
            cur.push((prev[j] + (rw != hw) as usize).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    (prev[h.len()], r.len())
}

async fn dictate(model: &Path, provider: &str, hotwords: Option<&str>) -> Result<()> {
    let t = Instant::now();
    let r = asr::load(model, provider, hotwords)?;
    eprintln!("model loaded in {:.1}s", t.elapsed().as_secs_f64());
    let mut typer = Typer::new()?;
    let (_portal, _session, mut keys) = portal::listen("F19").await?;
    eprintln!("ready: hold the push-to-talk key, speak, release");

    let mut mic = None;
    while let Some(k) = keys.next().await {
        match k {
            Key::Press if mic.is_none() => mic = Some(Mic::start()?),
            Key::Release => {
                let Some(m) = mic.take() else { continue };
                let samples = m.stop().await?;
                let t = Instant::now();
                let text = asr::transcribe(&r, &samples);
                eprintln!(
                    "{:.1}s audio, {:.3}s decode: {text}",
                    samples.len() as f64 / mic::SAMPLE_RATE as f64,
                    t.elapsed().as_secs_f64()
                );
                let ascii: String = text.chars().filter(|c| c.is_ascii() && !c.is_ascii_control()).collect();
                typer.type_text(&ascii)?;
            }
            _ => {}
        }
    }
    Ok(())
}
