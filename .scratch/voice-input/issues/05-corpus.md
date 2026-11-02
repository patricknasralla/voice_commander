# 05: Corpus

**What to build:** Every Utterance of 300 ms or more is appended to the Corpus: one JSON line (`timestamp` UTC, `duration_ms`, `model`, `vocabulary`, `raw_transcript`, `audio_file`) plus a compressed mono 16 kHz audio file alongside. Empty transcripts are kept. The Corpus stores the original Raw Transcript, not the ASCII-converted Dictated Text. Location defaults to the data directory, overridable by `corpus_dir`.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Each Utterance produces one JSON line and one audio file
- [ ] Empty transcripts recorded; < 300 ms holds not recorded
- [ ] Raw Transcript stored verbatim (newlines, non-ASCII intact)
- [ ] `corpus_dir` override respected
