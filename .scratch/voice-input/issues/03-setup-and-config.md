# 03: Setup and config: `voiceinput --setup`

**What to build:** `voiceinput --setup` downloads the chosen model to the models directory, verifies its checksum, asks the user to press their Push-to-talk Key in the terminal, and writes `config.toml` (`key`, `device`, `model`, `corpus_dir`). Sessions read config instead of hardcoded values, never touch the network, and refuse to start with a clear message if the model is missing.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Setup downloads and checksum-verifies the model; a bad checksum fails loudly
- [ ] Key capture writes the pressed key to config; that key is requested from the portal as the preferred trigger
- [ ] `device` = `auto` | `cpu` | `cuda` respected, `auto` following the spike's finding
- [ ] Session with no model exits with a message pointing to `voiceinput --setup`
- [ ] No network access outside setup
