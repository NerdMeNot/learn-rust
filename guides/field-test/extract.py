#!/usr/bin/env python3
"""Turns a tool's saved replies into the files the harness tests.

    python3 extract.py <tool> [<tool> ...]     # e.g. python3 extract.py claude-sonnet
    python3 extract.py --all

For each answers/<tool>/raw/<NN-name>.md (the model's full reply, saved as it came), writes
answers/<tool>/<NN-name>.rs with the contents of the FIRST ```rust code block, verbatim.
If the reply has no ```rust block, the .rs file is written empty (so the build passes and the
tests fail to compile against it), and the log says so. Nothing is edited, fixed or chosen by
hand. answers/<tool>/extract.log records what was taken from where.

A block starts at a line that is exactly ```rust (leading and trailing spaces allowed) and
ends at the next line that is exactly ``` (same allowance). A block with no closing fence
runs to the end of the reply, and the log says so.
"""
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TASKS = os.path.join(HERE, 'tasks')
ANSWERS = os.path.join(HERE, 'answers')
OPEN = re.compile(r'^\s*```rust\s*$')
CLOSE = re.compile(r'^\s*```\s*$')


def first_rust_block(text):
    """(code, first line number, last line number, closed) or None. Line numbers are 1-based
    and count the reply's lines, fences excluded."""
    lines = text.splitlines(keepends=True)
    for i, line in enumerate(lines):
        if OPEN.match(line):
            for j in range(i + 1, len(lines)):
                if CLOSE.match(lines[j]):
                    return ''.join(lines[i + 1:j]), i + 2, j, True
            return ''.join(lines[i + 1:]), i + 2, len(lines), False
    return None


def extract(tool):
    raw_dir = os.path.join(ANSWERS, tool, 'raw')
    if not os.path.isdir(raw_dir):
        sys.exit(f'no replies at {raw_dir}')
    tasks = set(os.listdir(TASKS))
    log = []
    for name in sorted(os.listdir(raw_dir)):
        task, ext = os.path.splitext(name)
        if ext != '.md':
            continue
        if task not in tasks:
            sys.exit(f'{name}: no task called {task} in tasks/')
        with open(os.path.join(raw_dir, name), encoding='utf-8') as f:
            reply = f.read()
        found = first_rust_block(reply)
        if found is None:
            code, note = '', 'no ```rust block in the reply: wrote an empty file'
        else:
            code, first, last, closed = found
            note = f'first ```rust block, reply lines {first}-{last}'
            if not closed:
                note += ' (no closing fence: taken to the end of the reply)'
        blocks = sum(1 for line in reply.splitlines() if OPEN.match(line))
        if blocks > 1:
            note += f'; the reply has {blocks} ```rust blocks, only the first is used'
        with open(os.path.join(ANSWERS, tool, f'{task}.rs'), 'w', encoding='utf-8') as f:
            f.write(code)
        log.append(f'{task}: {note}')
        print(f'{tool}/{task}: {note}')
    missing = sorted(tasks - {os.path.splitext(n)[0] for n in os.listdir(raw_dir)})
    for task in missing:
        log.append(f'{task}: no reply saved')
        print(f'{tool}/{task}: no reply saved')
    with open(os.path.join(ANSWERS, tool, 'extract.log'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(log) + '\n')


def main():
    args = sys.argv[1:]
    if args == ['--all']:
        args = sorted(d for d in os.listdir(ANSWERS) if os.path.isdir(os.path.join(ANSWERS, d)))
    if not args:
        sys.exit(__doc__)
    for tool in args:
        extract(tool)


if __name__ == '__main__':
    main()
