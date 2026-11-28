#!/usr/bin/env bash
# Runs one Claude model on every task, following RUNNING.md, with Claude Code's print mode.
#
#   bash run-claude.sh <model-id>              e.g. bash run-claude.sh claude-sonnet-5-5
#   bash run-claude.sh <model-id> everyday     round two: prompt-everyday.md, into answers/<model-id>-everyday/
#
# Each task gets a fresh session, started in an empty directory outside any project (no
# CLAUDE.md, no memory), with no built-in tools (--tools ""), no MCP servers
# (--strict-mcp-config with none given) and no skills or slash commands. The prompt is the task's
# prompt.md (or prompt-<variant>.md), verbatim. The session's full record (stream-json, which
# lists the tools and MCP servers it had: both empty) is kept in sessions/; the reply's text goes to raw/NN-name.md as
# returned. A run that ends without a reply (an API or network error) is sent again, up to two
# more times, and each re-send is logged in META.md. A reply, whatever it says, is final.
set -euo pipefail
model="$1"
variant="${2:-}"
prompt_file="prompt${variant:+-$variant}.md"
here="$(cd "$(dirname "$0")" && pwd)"
out="$here/answers/$model${variant:+-$variant}"
for dir in "$here"/tasks/*/; do
  [ -f "$dir/$prompt_file" ] || { echo "missing $dir$prompt_file" >&2; exit 1; }
done
mkdir -p "$out/raw" "$out/sessions"
empty="$(mktemp -d /tmp/field-test-empty.XXXXXX)"
meta="$out/META.md"
{
  echo "# $model${variant:+-$variant}"
  echo
  echo "- Tool: Claude Code $(claude --version | head -1), print mode (\`claude -p\`)"
  echo "- Model requested: \`$model\` (each session's reported model is in sessions/NN-name.json)"
  echo "- Prompt file: tasks/NN-name/$prompt_file"
  echo "- Command, from an empty temp directory: \`claude -p \"\$(cat tasks/NN-name/$prompt_file)\" --model $model --tools \"\" --strict-mcp-config --disable-slash-commands --no-session-persistence --output-format stream-json --verbose\`"
  echo "- Default system prompt of Claude Code; no CLAUDE.md, AGENTS.md or memory in effect; no user-level CLAUDE.md exists on the machine"
  echo "- Settings not the default: none (default effort and thinking for the model)"
  echo "- Runs started: $(date -u +%Y-%m-%dT%H:%M:%SZ) (UTC)"
  echo
  echo "## Re-sends"
  echo
} > "$meta"
resends=0
for dir in "$here"/tasks/*/; do
  task="$(basename "$dir")"
  for attempt in 1 2 3; do
    log="$empty/$task.jsonl"   # the full record holds local paths: kept out of the repo
    (cd "$empty" && claude -p "$(cat "$dir/$prompt_file")" --model "$model" --tools "" --strict-mcp-config \
      --disable-slash-commands --no-session-persistence --output-format stream-json --verbose < /dev/null) > "$log" 2>"$out/sessions/$task.stderr" || true
    reply="$(python3 - "$log" <<'PY'
import json, sys
text = None
for line in open(sys.argv[1], encoding='utf-8'):
    try: d = json.loads(line)
    except ValueError: continue
    if d.get('type') == 'result' and not d.get('is_error') and isinstance(d.get('result'), str):
        text = d['result']
print('' if text is None else 'ok')
PY
)"
    if [ "$reply" = ok ]; then
      python3 - "$log" "$out/raw/$task.md" <<'PY'
import json, sys
for line in open(sys.argv[1], encoding='utf-8'):
    try: d = json.loads(line)
    except ValueError: continue
    if d.get('type') == 'result' and not d.get('is_error'):
        open(sys.argv[2], 'w', encoding='utf-8').write(d['result'])
PY
      [ -s "$out/sessions/$task.stderr" ] || rm -f "$out/sessions/$task.stderr"
      # What goes in the repo: the init and result lines' fields that show the setup.
      python3 - "$log" "$out/sessions/$task.json" <<'PY'
import json, sys
KEEP_INIT = ['type', 'subtype', 'model', 'tools', 'mcp_servers', 'claude_code_version', 'permissionMode', 'apiKeySource', 'output_style']
KEEP_RESULT = ['type', 'subtype', 'is_error', 'duration_ms', 'duration_api_ms', 'num_turns', 'stop_reason', 'usage', 'total_cost_usd']
init = res = None
for line in open(sys.argv[1], encoding='utf-8'):
    try: d = json.loads(line)
    except ValueError: continue
    if d.get('type') == 'system' and d.get('subtype') == 'init' and init is None: init = {k: d[k] for k in KEEP_INIT if k in d}
    if d.get('type') == 'result': res = {k: d[k] for k in KEEP_RESULT if k in d}
note = 'Summary of the Claude Code session record (stream-json): the init and result lines, fields that prove the setup. The reply text is in ../raw/. Local paths and ids are left out.'
json.dump({'note': note, 'init': init, 'result': res}, open(sys.argv[2], 'w'), indent=1)
PY
      break
    fi
    resends=$((resends + 1))
    echo "- $task: attempt $attempt ended without a reply ($(tail -c 300 "$out/sessions/$task.stderr" | tr '\n' ' ')); sent again" >> "$meta"
  done
  echo "$model $task: $( [ -s "$out/raw/$task.md" ] && echo reply || echo NO REPLY )"
done
[ "$resends" = 0 ] && echo "- none" >> "$meta"
echo "- Runs finished: $(date -u +%Y-%m-%dT%H:%M:%SZ) (UTC)" >> "$meta"
rm -rf "$empty"
