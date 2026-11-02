# 06: Vocabulary

**What to build:** Vocabulary is the union of the global file in the config directory and the first project `.voice_command/vocabulary.txt` found walking up from the Session's starting directory (stopping at the git root or home). One term per line, `#` comments and blank lines ignored. Re-read on every Utterance, passed to the Transcriber as hotwords if the spike found them supported, and recorded in each Corpus entry.

**Blocked by:** 05

**Status:** ready-for-agent

- [ ] Global + project terms merged; either file may be absent
- [ ] Walk-up finds a project file from a subdirectory and stops at the git root/home
- [ ] Edits take effect on the next Utterance without restart
- [ ] Hotwords passed to the Transcriber when supported; ignored otherwise
- [ ] Corpus entries list the terms in effect
- [ ] Tests cover walk-up stopping and merge/comment parsing
