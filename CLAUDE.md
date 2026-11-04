# Rules

- Commits and PRs: no `Co-Authored-By`, `Claude-Session` or "Generated with Claude Code" lines. Commit messages describe the change only.
- Use `uv` for Python (`uv run`, `uv pip`, `uv venv`), never bare `python` or `pip`.
- Never mention BlueTTS in the README or docs. Compare against espeak-ng and WikiPron gold.
- No CC BY-SA data in `src/`; Wiktionary lexicons stay out of the wheel.
