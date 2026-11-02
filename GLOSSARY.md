# Voice Command

A local, single-user dictation tool: hold a key, speak, and English text is typed into whichever window has focus. Nothing leaves the machine.

## Language

**Utterance**:
The audio captured during one hold of the Push-to-talk Key.
_Avoid_: Recording, clip

**Push-to-talk Key**:
The key held to capture an Utterance; release ends capture.
_Avoid_: Hotkey, trigger

**Raw Transcript**:
The verbatim text the speech model produces from an Utterance, disfluencies included.
_Avoid_: Transcription, raw text

**Cleanup**:
The pass that turns a Raw Transcript into Dictated Text by removing disfluencies (fillers, stutters, repeats, abandoned starts) and fixing punctuation, while keeping the speaker's own words and order.
_Avoid_: Parsing, post-processing, polishing

**Dictated Text**:
The single-line text typed into the focused window, derived from a Raw Transcript (optionally via Cleanup). Never contains a newline; never auto-submitted.
_Avoid_: Output, result, parsed text

**Session**:
One run of the tool, from the terminal command that starts it to its exit; models occupy memory only during a Session. Distinct from a Claude Code session.
_Avoid_: Daemon, service

**Standalone Session**:
A Session running in the foreground of its own terminal, showing its status there.

**Attached Session**:
A Session started alongside a Claude Code instance in the same terminal and directory, ending when that instance exits.
_Avoid_: Headless session, slaved session

**Vocabulary**:
The user-maintained set of domain terms (tool names, identifiers, jargon) that biases recognition toward correct spellings. The union of a global list and an optional project list.
_Avoid_: Dictionary, hotwords, custom words

**Corpus**:
The local, ever-growing record of every Utterance's Raw Transcript, collected during normal use as source material for building Cleanup.
_Avoid_: Log, history, dataset
