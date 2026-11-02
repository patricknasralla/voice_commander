# 02: Tracer: hold-to-dictate in `voiceinput`

**What to build:** Running `voiceinput` starts a Standalone Session. Holding F13, speaking, and releasing types the Dictated Text into the focused window. Introduces the Session core and its ports with real adapters: portal Key Listener, PipeWire Audio Source, sherpa-onnx Transcriber, uinput Text Typer. Model path and key may be hardcoded (removed in 03). Status lines go to the terminal; Ctrl+C ends the Session and frees all memory.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Hold F13 → speak → release types the transcript into the focused window (Ghostty and a browser verified by hand)
- [ ] Dictated Text is a single line: newlines and whitespace runs become single spaces; non-ASCII transliterated to ASCII
- [ ] Enter is never typed
- [ ] Empty transcript types nothing
- [ ] Ctrl+C exits and the process releases RAM/VRAM
- [ ] Tests cover the Dictated Text conversion
