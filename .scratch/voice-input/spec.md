Status: ready-for-agent

# Spec: Voice input v1

## Problem Statement

I want to talk to Claude Code (and other apps) by voice instead of typing. Commercial dictation tools such as Wispr Flow send my audio to remote servers, and I have no way of knowing what happens to my recordings and transcripts. I want dictation that runs entirely on my own machine, uses my hardware (RTX 5090, 32-core CPU), and never touches the network except for an explicit model download. I also don't want a background service permanently holding gigabytes of RAM/VRAM: models must only be resident while I'm actually using the tool.

## Solution

A local, single-user, English-only dictation tool written in Rust. I start a **Session** from a terminal: `claudevoice` starts an **Attached Session** alongside a Claude Code instance in the current directory; `voiceinput` starts a **Standalone Session** in its own terminal. While a Session runs, I hold the **Push-to-talk Key** (default F13), speak, and release. The **Utterance** is transcribed locally by a speech model run through sherpa-onnx, and the resulting single-line ASCII **Dictated Text** is typed into whichever window has focus — never followed by Enter. Every Utterance's audio and **Raw Transcript** are kept in a local **Corpus**, which later becomes training material for a **Cleanup** model (not part of v1). A user-maintained **Vocabulary** (global plus per-project) biases recognition toward correct spellings of technical terms where the chosen model supports it. When the Session ends, all memory is released.

## User Stories

1. As the user, I want to run `voiceinput --setup` once, so that the speech model is downloaded explicitly and verified by checksum, and no other command ever uses the network.
2. As the user, I want setup to ask me to press the key I want for push-to-talk, so that I can pick my key without editing config by hand.
3. As the user, I want the captured key written to my config file, so that I can also change it there later.
4. As the user, I want F13 as the default Push-to-talk Key, so that it never collides with keys I type with.
5. As the user, I want `claudevoice` to start Claude Code and a Session together in my current directory, so that one command gives me a voice-enabled Claude.
6. As the user, I want `claudevoice` to start `claude` immediately while the model loads in the background, so that I'm never waiting to start working.
7. As the user, I want a "ready" tone when the model has finished loading, so that I know dictation is available.
8. As the user, I want an error tone if I press the Push-to-talk Key before the model is ready, so that I don't think I've been heard when I haven't.
9. As the user, I want the Attached Session to end when the `claude` it started exits, so that RAM and VRAM are freed without me killing anything.
10. As the user, I want `voiceinput` to run a Standalone Session in the foreground of its own terminal with status output, so that I can dictate into any app without Claude Code and see what's happening.
11. As the user, I want Ctrl+C in a Standalone Session's terminal to end it and free all memory, so that reclaiming my GPU/RAM is trivial.
12. As the user, I want nothing to autostart at login, so that no process sits on my memory unless I started it.
13. As the user, I want to hold the Push-to-talk Key to record and release it to stop, so that recording only happens while I'm deliberately pressing.
14. As the user, I want a short start tone and stop tone around each Utterance, so that I know recording state while my focus is in another window.
15. As the user, I want holds shorter than 300 ms ignored, so that accidental taps don't type anything or pollute the Corpus.
16. As the user, I want recording to auto-stop after 2 minutes with an error tone and transcribe what was captured, so that a stuck key never records forever.
17. As the user, I want transcription to happen on release and finish within about 1–2 seconds, so that dictation feels responsive.
18. As the user, I want the most accurate speech model that meets that latency, so that I spend as little time as possible fixing transcripts.
19. As the user, I want the Dictated Text typed into whichever window has focus, so that I can dictate into Claude Code, a browser, or any other app.
20. As the user, I want Dictated Text never to contain a newline, so that typing it into Claude Code never submits a half-finished prompt.
21. As the user, I want Enter never pressed automatically, so that I can review and hand-edit the text before sending it.
22. As the user, I want non-ASCII characters converted to ASCII equivalents before typing (curly quotes to straight, em dash to hyphen, accented letters to plain), so that typing never fails or produces garbage.
23. As the user, I want the text typed rather than pasted, so that my clipboard is never clobbered.
24. As the user, I want an empty transcript (silence) to type nothing, so that false triggers are harmless.
25. As the user, I want a global Vocabulary file in my config directory, so that terms I use everywhere are always recognised.
26. As the user, I want a project Vocabulary file found by walking up from the Session's starting directory, so that starting in a subdirectory still picks up the repo's terms.
27. As the user, I want the walk-up to stop at the git root or my home directory, so that unrelated parent directories don't leak terms in.
28. As the user, I want global and project Vocabulary combined, so that project terms add to rather than replace global ones.
29. As the user, I want Vocabulary files to support one term per line and `#` comments, so that they're trivial to edit.
30. As the user, I want Vocabulary re-read on every Utterance, so that edits take effect without restarting the Session.
31. As the user, I want every Utterance's Raw Transcript and compressed audio saved to the Corpus, so that I accumulate training data for a future Cleanup model and can re-transcribe with better models later.
32. As the user, I want empty-transcript Utterances kept in the Corpus, so that false triggers can be analysed.
33. As the user, I want each Corpus entry to record timestamp, duration, model, Vocabulary in effect, Raw Transcript, and audio file name, so that the data is self-describing.
34. As the user, I want the Corpus to keep the original Raw Transcript, not the ASCII-converted typed text, so that training data is faithful.
35. As the user, I want the Corpus under `~/.local/share/voice_command/corpus/` by default but relocatable via config, so that it stays out of my dotfiles but I can move it.
36. As the user, I want models stored under `~/.local/share/voice_command/models/`, so that all generated data lives in one place.
37. As the user, I want only one Session running at a time, so that an Utterance is never typed twice.
38. As the user, I want a second `claudevoice` to still start `claude` and print one line saying voice input is already running (pid and project), so that I'm not blocked and understand why there's no second Session.
39. As the user, I want Attached Session errors shown as KDE notifications plus an error tone, so that I notice problems even though Claude Code owns the terminal.
40. As the user, I want a Session to refuse to start with a clear message if the model is missing, so that I know to run setup instead of it silently downloading.
41. As the user, I want speech recognition to run on the GPU if it works on my 5090, and otherwise on the CPU at full precision, so that I get the best accuracy without being blocked by driver issues.
42. As the user, I want a config option to force CPU or GPU, so that I can free the GPU for other work.
43. As the user, I want the Push-to-talk Key not to reach the focused app, so that pressing it has no side effects there.
44. As the user, I want no special group memberships or root access required, so that installing the tool doesn't weaken my system's security.

## Implementation Decisions

- **Language:** Rust for the application. Future Cleanup training is a separate Python effort exporting a model; not part of this spec.
- **Speech recognition:** sherpa-onnx (ADR-0002). Primary candidate is Parakeet-TDT 0.6B; final model chosen by the spike (see Further Notes). fp32 weights, never int8. GPU if it works on Blackwell (`sm_120`), else CPU; overridable by a `device` config value.
- **Modules:**
  - **Session core** — device-independent logic: Session state (loading / ready / recording / transcribing), key press/release handling, 300 ms minimum and 2-minute maximum hold rules, the not-ready rule, Raw Transcript → Dictated Text conversion (newlines → spaces, collapse whitespace, ASCII transliteration), Vocabulary resolution and merging, Corpus entry creation, cue selection. Talks to the outside world only through the ports below.
  - **Ports** (traits) with v1 adapters:
    - Key Listener → xdg-desktop-portal GlobalShortcuts via `ashpd` (ADR-0001), emitting press/release. Preferred trigger comes from config.
    - Clock → system time.
    - Audio Source → PipeWire capture, 16 kHz mono.
    - Transcriber → sherpa-onnx offline recognizer; takes audio + Vocabulary, returns Raw Transcript. Vocabulary is passed as hotwords only if the chosen model supports them; otherwise ignored in v1.
    - Text Typer → virtual keyboard via `/dev/uinput` (user already has ACL access), US layout, typing character by character.
    - Cues → short sounds via PipeWire; `notify-send` for errors in Attached Sessions.
    - Storage → filesystem for config, Vocabulary, Corpus, lock file.
- **Commands:**
  - `voiceinput` — Standalone Session, foreground, status lines to the terminal, ends on Ctrl+C.
  - `voiceinput --setup` — downloads and checksums the model, runs the key-capture prompt (reads the key from the focused terminal), writes config. The only network access in the tool.
  - `claudevoice` — starts `claude` as a child in the same terminal and current directory, plus an Attached Session that loads the model in the background and exits when the child exits. Session output never goes to the terminal; cues and notifications only.
- **Single instance:** a lock file (holding pid and project directory) enforces one Session at a time; stale locks from dead pids are reclaimed.
- **Paths:**
  - Config and global Vocabulary: `~/.config/voice_command/` (`config.toml`, `vocabulary.txt`).
  - Project Vocabulary: first `.voice_command/vocabulary.txt` found walking up from the Session's starting directory, stopping at the git root or home.
  - Corpus: `~/.local/share/voice_command/corpus/`, overridable via `corpus_dir`.
  - Models: `~/.local/share/voice_command/models/`.
- **Config keys (v1):** `key` (default `F13`), `device` (`auto` | `cpu` | `cuda`), `model`, `corpus_dir`.
- **Corpus format:** append-only JSON Lines, one entry per Utterance (≥ 300 ms): `timestamp` (precise, UTC), `duration_ms`, `model`, `vocabulary` (terms in effect), `raw_transcript`, `audio_file`. Audio stored alongside as compressed mono 16 kHz (FLAC or Opus). Kept forever; deletion is manual.
- **Platform scope:** Linux/Wayland only for v1. Key Listener and Text Typer are the only platform-specific seams, so a Windows adapter is an isolated addition later.

## Testing Decisions

- We're in the move-fast stage: tests are minimal and only cover non-obvious behaviour or tricky logic. No tests for plumbing, adapters, or anything verified by using the tool once.
- A good test exercises external behaviour of the Session core through its ports (scripted key events, fake clock, canned Transcriber output, recording Text Typer/Cues, temporary directory for storage) and asserts on what was typed, which cues fired, and what reached the Corpus. Never assert on internal state.
- Single seam: the Session core. Candidate cases worth a test:
  - Hold timing edges: < 300 ms ignored (nothing typed, no Corpus entry); 2-minute auto-stop transcribes and fires the error cue.
  - Key press before the model is ready → error cue, nothing recorded.
  - Dictated Text conversion: newlines and runs of whitespace become single spaces; non-ASCII transliterated; the Corpus keeps the original.
  - Vocabulary walk-up: stops at the git root/home; global + project merge; comments and blank lines ignored.
  - Lock file: a stale lock from a dead pid is reclaimed.
- Real adapters (portal, PipeWire, sherpa-onnx, uinput, notify-send) are not tested automatically; they're checked by hand and by the spike.
- Prior art: none. The repo has no code yet.

## Out of Scope

- Cleanup (the language-model pass removing disfluencies) and any model training. The Corpus collects the material for it.
- Vocabulary biasing if the chosen speech model or sherpa-onnx doesn't support hotwords for it.
- Streaming / partial transcription while speaking.
- Terminal-proxy mode (injecting into Claude Code's PTY directly).
- Windows, macOS, X11, and non-KDE desktops (may happen to work, not targeted).
- evdev key reading.
- Pairing the Corpus with hand-edited prompts sent to Claude Code (deliberately rejected: hand edits reflect intent an outside observer can't see and would muddy training).
- Any logging beyond the Corpus.
- Non-English languages; non-US keyboard layouts.
- Auto-submitting text (pressing Enter).
- Multiple concurrent Sessions or per-window project Vocabulary.

## Further Notes

- **Spike first.** Before building, a spike must answer:
  1. Does sherpa-onnx have official Rust bindings, or only the community `sherpa-rs` crate, and which is better maintained?
  2. Do sherpa-onnx's GPU builds run on Blackwell (`sm_120`)? This decides `device = auto`.
  3. Do hotwords work with TDT and the other candidate models?
  4. Model selection: check the current Open ASR leaderboard and evaluate the top 2–3 English models that sherpa-onnx supports, at fp32, on about 20 of the user's own Utterances (including Vocabulary terms). Pick the most accurate model that transcribes a 10-second Utterance in ≤ 1 s, or ≤ 2 s if the extra time buys accuracy.
  5. Does KDE's GlobalShortcuts portal reliably deliver key-release (`Deactivated`) events?
- Relevant decision records: ADR-0001 (portal over evdev), ADR-0002 (sherpa-onnx now, `ort` deferred). Domain terms come from the root glossary.
- **Rejected approach:** a long-running daemon. It was rejected explicitly, because the GPU must be fully reclaimable by ending the Session.
