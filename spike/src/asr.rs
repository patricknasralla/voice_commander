use std::path::Path;

use anyhow::{Context, Result, bail};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig};

use crate::mic::SAMPLE_RATE;

/// Builds a recognizer for a model directory, picking the model family from the dir name.
pub fn load(dir: &Path, provider: &str, hotwords_file: Option<&str>) -> Result<OfflineRecognizer> {
    let name = dir.file_name().unwrap().to_string_lossy().to_string();
    let p = |f: &str| Some(dir.join(f).to_string_lossy().to_string());
    let mut c = OfflineRecognizerConfig::default();
    let m = &mut c.model_config;
    m.provider = Some(provider.into());
    m.num_threads = 8;
    if name.contains("parakeet") {
        m.transducer.encoder = p("encoder.onnx");
        m.transducer.decoder = p("decoder.onnx");
        m.transducer.joiner = p("joiner.onnx");
        m.tokens = p("tokens.txt");
        m.model_type = Some("nemo_transducer".into());
    } else if name.contains("canary") {
        m.canary.encoder = p("encoder.onnx");
        m.canary.decoder = p("decoder.onnx");
        m.canary.src_lang = Some("en".into());
        m.canary.tgt_lang = Some("en".into());
        m.canary.use_pnc = true;
        m.tokens = p("tokens.txt");
    } else if name.contains("whisper-turbo") {
        m.whisper.encoder = p("turbo-encoder.onnx");
        m.whisper.decoder = p("turbo-decoder.onnx");
        m.whisper.language = Some("en".into());
        m.whisper.task = Some("transcribe".into());
        m.whisper.tail_paddings = -1;
        m.tokens = p("turbo-tokens.txt");
    } else {
        bail!("unknown model family: {name}");
    }
    if let Some(h) = hotwords_file {
        c.decoding_method = Some("modified_beam_search".into());
        c.max_active_paths = 4;
        c.hotwords_file = Some(h.into());
        c.hotwords_score = 2.0;
        c.model_config.modeling_unit = Some("bpe".into());
        c.model_config.bpe_vocab = p("bpe.vocab");
    }
    OfflineRecognizer::create(&c).context("recognizer create failed (see stderr)")
}

pub fn transcribe(r: &OfflineRecognizer, samples: &[f32]) -> String {
    let s = r.create_stream();
    s.accept_waveform(SAMPLE_RATE, samples);
    r.decode(&s);
    s.get_result().map(|res| res.text.trim().to_string()).unwrap_or_default()
}
