# claude-fable-5-2

- Tool: Claude Code 2.1.332 (Claude Code), print mode (`claude -p`)
- Model requested: `claude-fable-5-2` (each session's reported model is in sessions/NN-name.json)
- Command, from an empty temp directory: `claude -p "$(cat tasks/NN-name/prompt.md)" --model claude-fable-5-2 --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence --output-format stream-json --verbose`
- Default system prompt of Claude Code; no CLAUDE.md, AGENTS.md or memory in effect; no user-level CLAUDE.md exists on the machine
- Installed Claude Code plugins loaded but unused: skills and slash commands were disabled and each session reports no tools and no MCP servers (sessions/*.json)
- Session records in sessions/ are summaries (init and result lines); local paths, ids and the plugin list are left out
- Settings not the default: none (default effort and thinking for the model)
- Runs started: 2026-11-28T13:41:19Z (UTC)

## Re-sends

- none
- Runs finished: 2026-11-28T13:46:16Z (UTC)
