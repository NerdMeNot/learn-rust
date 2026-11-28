# claude-sonnet-5-5-everyday

- Tool: Claude Code 2.1.332 (Claude Code), print mode (`claude -p`)
- Model requested: `claude-sonnet-5-5` (each session's reported model is in sessions/NN-name.json)
- Prompt file: tasks/NN-name/prompt-everyday.md
- Command, from an empty temp directory: `claude -p "$(cat tasks/NN-name/prompt-everyday.md)" --model claude-sonnet-5-5 --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence --output-format stream-json --verbose`
- Default system prompt of Claude Code; no CLAUDE.md, AGENTS.md or memory in effect; no user-level CLAUDE.md exists on the machine
- Settings not the default: none (default effort and thinking for the model)
- Runs started: 2026-11-28T14:11:27Z (UTC)

## Re-sends

- none
- Runs finished: 2026-11-28T14:19:11Z (UTC)
