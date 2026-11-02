# 04: Hold rules and cues

**What to build:** The Session plays short tones for start, stop, ready, and error. Holds under 300 ms are ignored entirely. Holds reaching 2 minutes auto-stop, transcribe what was captured, and play the error tone. Pressing the Push-to-talk Key before the model is ready plays the error tone and records nothing.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Start/stop tones on each Utterance; ready tone once the model is loaded
- [ ] < 300 ms hold: nothing transcribed, typed, or stored
- [ ] 2-minute auto-stop transcribes and plays the error tone
- [ ] Key before ready: error tone, nothing recorded
- [ ] Tests cover the timing edges and the not-ready rule via a fake clock
