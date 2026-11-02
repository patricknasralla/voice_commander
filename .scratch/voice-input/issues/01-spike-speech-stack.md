# 01: Spike: confirm speech stack and pick the model

**What to build:** Answers to the spec's five spike questions, written up in this ticket under `## Answer`, plus a throwaway Rust program proving the path: record one Utterance, transcribe it with sherpa-onnx, type it via uinput. Decides bindings, device, model, hotword support, and portal key-release reliability for every later ticket.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

Needs the user to record ~20 Utterances (including Vocabulary-style technical terms) for the accuracy comparison; ask for them when the harness is ready.

- [ ] Rust bindings chosen: official sherpa-onnx bindings vs `sherpa-rs`, with maintenance evidence
- [ ] GPU build tested on the RTX 5090 (`sm_120`); CPU fp32 latency measured either way
- [ ] Hotword support confirmed or ruled out for each candidate model
- [ ] Current Open ASR leaderboard checked; top 2–3 sherpa-onnx-supported English models compared at fp32 on the user's Utterances; winner picked under the ≤ 1 s (≤ 2 s if more accurate) latency rule for a 10 s Utterance
- [ ] KDE GlobalShortcuts portal confirmed to deliver press and release (`Activated`/`Deactivated`)
- [ ] Throwaway program types one transcribed Utterance into the focused window
