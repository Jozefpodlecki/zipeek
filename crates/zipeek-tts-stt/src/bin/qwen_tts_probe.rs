use std::{env, error::Error, fs, path::PathBuf, time::Instant};

use candle_core::Device;
use serde_json::{Value, json};
use zipeek_tts_stt::audio_processing::SpeechLoudness;
use zipeek_tts_stt::candle_tts::{
    qwen::{
        codec::SpeechCodebookDecoder,
        config::Speaker,
        model::{QwenTtsCodePredictor, QwenTtsTalker},
        sampling::{GenerationSampling, SamplingRng, SynthesisPolicy},
        tokenizer::MandarinBpeTokenizer,
    },
    waveform::encode_mono_pcm16_wav,
};
use zipeek_tts_stt::{
    acoustic_analysis::measure_waveform,
    audio_codec::{decode_cache_flac, decode_tts_wav, encode_cache_flac},
};
use zipeek_tts_stt_client::SynthesisProfile;

fn main() -> Result<(), Box<dyn Error>> {
    let _logging = zipeek_logging::init("info").map_err(std::io::Error::other)?;
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    if args.len() != 3 {
        return Err("usage: qwen_tts_probe MODEL_ROOT CASES.json NEW_OUTPUT_DIRECTORY".into());
    }
    if args[0] == "process" {
        let input = fs::read(&args[1])?;
        let output = PathBuf::from(&args[2]);
        fs::create_dir(&output)?;
        let (samples, rate) = decode_tts_wav(&input).map_err(|error| error.to_string())?;
        let policy = SpeechLoudness::from_env()?;
        let processed = policy
            .process_wav(input.clone())
            .map_err(|error| error.to_string())?;
        let (after, after_rate) = decode_tts_wav(&processed).map_err(|error| error.to_string())?;
        let flac = encode_cache_flac(&processed, &[]).map_err(|error| error.to_string())?;
        let restored = decode_cache_flac(&flac).map_err(|error| error.to_string())?;
        fs::write(output.join("original.wav"), input)?;
        fs::write(output.join("processed.wav"), &processed)?;
        fs::write(output.join("processed.flac"), &flac)?;
        let report = json!({
            "processing_identity": policy.cache_identity(),
            "before": measure_waveform(&samples, rate)?.to_json(),
            "after": measure_waveform(&after, after_rate)?.to_json(),
            "flac_roundtrip_exact": restored == processed,
        });
        fs::write(
            output.join("measurements.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        return Ok(());
    }
    let root = PathBuf::from(&args[0]);
    let case_bytes = fs::read(&args[1])?;
    if case_bytes.len() > 64 * 1024 {
        return Err("diagnostic case file exceeds 64 KiB".into());
    }
    let cases: Vec<Value> = serde_json::from_slice(&case_bytes)?;
    if cases.is_empty() || cases.len() > 64 {
        return Err("provide between one and sixty-four diagnostic cases".into());
    }
    let output = PathBuf::from(&args[2]);
    fs::create_dir(&output)?;
    let device = Device::new_cuda(0)?;
    let tokenizer = MandarinBpeTokenizer::load(&root)?;
    eprintln!(
        "Loading talker, predictor and speech decoder from {}",
        root.display()
    );
    let mut talker = QwenTtsTalker::load(&root, &device)?;
    let mut predictor = QwenTtsCodePredictor::load(&root, &device)?;
    let decoder = SpeechCodebookDecoder::load(&root, &device)?;
    let language_tokens = talker.config.speaker_language_tokens.clone();
    for (index, case) in cases.iter().enumerate() {
        let name = case["name"].as_str().ok_or("case requires name")?;
        if name.is_empty()
            || name.len() > 80
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err("diagnostic names must be short ASCII filename components".into());
        }
        let text = case["text"].as_str().ok_or("case requires text")?;
        if text.is_empty() || text.len() > 4096 || text.chars().any(char::is_control) {
            return Err("invalid diagnostic text".into());
        }
        let speaker =
            Speaker::parse(case["speaker"].as_str().unwrap_or("eric")).ok_or("invalid speaker")?;
        let mut policy = SynthesisPolicy::for_profile(SynthesisProfile::Pronunciation);
        policy.speaker = speaker;
        match case["sampling"].as_str().unwrap_or("pronunciation") {
            "pronunciation" => {}
            "checkpoint" => {
                policy.talker = GenerationSampling::default();
                policy.predictor = GenerationSampling::default();
            }
            _ => return Err("sampling must be pronunciation or checkpoint".into()),
        }
        let seed = case["seed"].as_u64().unwrap_or_else(SamplingRng::entropy_seed);
        policy.fixed_seed = Some(seed);
        talker.config.speaker_language_tokens = language_tokens.clone();
        if let Some(token) = case["language_token"].as_u64() {
            let token = u32::try_from(token)?;
            if token as usize >= talker.config.talker.vocab_size {
                return Err("diagnostic language token is outside codec vocabulary".into());
            }
            talker
                .config
                .speaker_language_tokens
                .insert(speaker.key().to_owned(), token);
        }
        let tokens = tokenizer.encode_assistant_mandarin(text)?;
        let prefix = talker.config.mandarin_codec_prefix(speaker)?;
        let base = format!("{index:02}-{name}");
        if output.join(format!("{base}.json")).exists() {
            return Err("refusing to replace a diagnostic artifact".into());
        }
        eprintln!(
            "Case {base}: speaker={} prefix={prefix:?} text_tokens={:?} policy={policy:?}",
            speaker.key(),
            &tokens[3..tokens.len() - 2]
        );
        let started = Instant::now();
        talker.reset();
        let inference_seconds = started.elapsed().as_secs_f64();
        let mut frames = 0;
        let codes = talker.generate_custom_voice_codes_with_policy(
            &mut predictor,
            &tokens,
            &device,
            375,
            &mut |count| {
                frames = count;
                if count == 1 || count % 24 == 0 {
                    eprintln!("{base}: {count} acoustic frames");
                }
            },
            &|| false,
            policy,
            seed,
        );
        talker.reset();
        let mut report = json!({
            "case":case,"model_root":root,"text_tokens":tokens,"codec_prefix":prefix,
            "policy":format!("{policy:?}"),"seed":seed,"frames":frames,"sample_rate":24000,
            "inference_seconds": inference_seconds,
        });
        match codes {
            Ok(codes) => {
                let decoding_started = Instant::now();
                report["codes"] = json!(codes);
                match decoder.decode_waveform(&codes, &device) {
                    Ok(samples) => {
                        report["decoding_seconds"] =
                            json!(decoding_started.elapsed().as_secs_f64());
                        report["decoder_measurements"] =
                            measure_waveform(&samples, 24000)?.to_json();
                        let float_bytes: Vec<u8> = samples
                            .iter()
                            .flat_map(|sample| sample.to_le_bytes())
                            .collect();
                        fs::write(output.join(format!("{base}.f32le")), float_bytes)?;
                        let wav = encode_mono_pcm16_wav(&samples, 24_000)
                            .map_err(|error| format!("WAV encoding: {error:?}"))?;
                        let wav_path = output.join(format!("{base}.wav"));
                        fs::write(&wav_path, &wav)?;
                        let (pcm, rate) =
                            decode_tts_wav(&wav).map_err(|error| error.to_string())?;
                        report["pcm_measurements"] = measure_waveform(&pcm, rate)?.to_json();
                        let flac =
                            encode_cache_flac(&wav, &[]).map_err(|error| error.to_string())?;
                        fs::write(output.join(format!("{base}.flac")), &flac)?;
                        match decode_cache_flac(&flac) {
                            Ok(restored) => report["flac_roundtrip_exact"] = json!(restored == wav),
                            Err(error) => report["flac_roundtrip_error"] = json!(error.to_string()),
                        }
                        report["wav"] = json!(wav_path);
                        report["duration_seconds"] = json!(samples.len() as f64 / 24000.0);
                        report["peak"] = json!(
                            samples
                                .iter()
                                .fold(0.0_f32, |peak, sample| peak.max(sample.abs()))
                        );
                        report["clipped_float_samples"] =
                            json!(samples.iter().filter(|sample| sample.abs() > 1.0).count());
                    }
                    Err(error) => report["error"] = json!(error.to_string()),
                }
            }
            Err(error) => report["error"] = json!(error.to_string()),
        }
        report["elapsed_seconds"] = json!(started.elapsed().as_secs_f64());
        fs::write(
            output.join(format!("{base}.json")),
            serde_json::to_vec_pretty(&report)?,
        )?;
        eprintln!(
            "Case {base} finished in {:.2}s: frames={frames}, error={}",
            started.elapsed().as_secs_f64(),
            report
                .get("error")
                .map_or("none".to_owned(), Value::to_string)
        );
    }
    Ok(())
}
