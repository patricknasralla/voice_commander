## Agent skills

### Issue tracker

Issues tracked as local markdown files under `.scratch/<feature>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`), recorded as `Status:` lines. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one `GLOSSARY.md` + `docs/adr/` at repo root. See `docs/agents/domain.md`.

## Code Principles

- **Stay in scope.** Read this file plus only the files you are pointed to. Don't explore the wider project.
- **Be minimalist.** Write the least code and documentation that does the job.
- **Do not write tests for obvious code.** Tests should cover non-obvious behavior, gotchas, edge cases and side effects.

## Code Style

- Idiomatic Rust.
  - `src/foo.rs` + `src/foo/`, never `mod.rs`.
- Keep modules small and focused on a single struct.
  - for complex modules, split into smaller submodules. Nest these under the main module as `mainmodule/submodule.rs`. Public submodules should be exported via `pub mod submodule;` in the main module.
  - It is okay to have locally used enums, structs, or functions in a single module.
- Explicit over clever.
- Cut any line that doesn't earn its place.
- Comment only the non-obvious; don't restate the code.
- One-line docstring only when it states what the signature can't: input format, return shape, or key/complex behavior.

## Ticket workflow

1. Claude implements the ticket.
2. User reviews with `reviewy`, which writes PR-style comments to a `.md` file in `.reviewy/` at the repo root.
3. Claude addresses each comment: make the change, or discuss it in chat.
4. Never commit before the user approves the reviewy review; this overrides any skill that commits on completion. Once approved, commit directly to `main`. No branches.
