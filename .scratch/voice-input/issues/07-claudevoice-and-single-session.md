# 07: `claudevoice` and single-Session rule

**What to build:** `claudevoice` starts `claude` immediately in the current terminal and directory, with an Attached Session loading the model in the background (ready tone when done). The Session writes nothing to the terminal; errors surface as KDE notifications plus the error tone. It ends when `claude` exits. A lock file (pid, project directory) enforces one Session at a time: a second `claudevoice` still starts `claude` and prints one line saying voice input is already running (pid, project). Stale locks from dead pids are reclaimed. `voiceinput` honours the same lock.

**Blocked by:** 04

**Status:** ready-for-agent

- [ ] `claude` usable immediately; ready tone once the model loads
- [ ] Session exits and frees memory when `claude` exits
- [ ] No Session output in the Claude Code terminal; errors via notification + tone
- [ ] Second launch starts `claude` alone with the one-line warning
- [ ] Stale lock reclaimed
- [ ] Test covers stale-lock reclamation
