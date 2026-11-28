#!/usr/bin/env python3
"""Writes guide.yaml: one session per answer file, so adding a tool is adding files.

    python3 generate.py

For every answers/<tool>/<NN-name>.rs that matches a task in tasks/, writes a session
`<tool>--<NN-name>` that copies harness/ as the project, drops the answer in as src/lib.rs
and the task's hidden tests in as tests/, and runs the checks as separate steps, each with
`expect: any`: an answer that does not build, warns or fails tests is a result.

A folder for round two (`answers/<tool>-everyday/`, replies to prompt-everyday.md) is just another
tool folder: its sessions run the same hidden tests in the same harness.

Run it after extract.py, then `bun run extract --only guide:field-test` in website/.
The reference answers (answers/reference/) must be byte-for-byte the tasks' reference.rs.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TASKS = os.path.join(HERE, 'tasks')
ANSWERS = os.path.join(HERE, 'answers')

# Tasks whose tests measure time or concurrency: their test step can differ from run to run,
# so the page shows the committed run (`varies: true`).
TIMING = {'06-bounded-concurrency'}

REVIEW_FLAGS = ' '.join(f'-W clippy::{l}' for l in [
    'cast_possible_truncation', 'cast_sign_loss', 'or_fun_call', 'let_underscore_must_use', 'undocumented_unsafe_blocks'])

STEPS = [
    ('cargo build', None, None),
    ('python3 check.py clippy', "$ cargo clippy    # run by harness/check.py: Clippy's default lints, then counted", None),
    ('python3 check.py clippy --guardrails',
     '$ cargo clippy -- -D warnings    # run by harness/check.py, with the guardrail [lints] table added to Cargo.toml; then counted', None),
    ('python3 check.py clippy --review',
     f'$ cargo clippy -- {REVIEW_FLAGS}    # run by harness/check.py; then counted', None),
    ('python3 check.py test',
     '$ cargo test    # run by harness/check.py: each hidden test on its own, with a 10-second limit; then counted', 600),
    ('python3 check.py markers', '$ python3 check.py markers    # patterns counted in src/lib.rs, outside #[cfg(test)], comments and strings removed', None),
]


def q(s):
    """A YAML single-quoted string."""
    return "'" + s.replace("'", "''") + "'"


def session(tool, task):
    tests = sorted(n for n in os.listdir(os.path.join(TASKS, task, 'tests')) if n.endswith('.rs'))
    out = [f'  {tool}--{task}:', '    dir: harness', '    overlay:', f'      src/lib.rs: answers/{tool}/{task}.rs']
    out += [f'      tests/{n}: tasks/{task}/tests/{n}' for n in tests]
    out.append('    steps:')
    for cmd, show, timeout in STEPS:
        out.append(f'      - cmd: {q(cmd)}')
        if show:
            out.append(f'        show: {q(show)}')
        out.append('        expect: any')
        if timeout:
            out.append(f'        timeout: {timeout}')
        if cmd.endswith(' test') and task in TIMING:
            out.append('        varies: true')
    return out


# Each lint the answers triggered: its group and default level, read from Clippy itself.
GROUP_LINTS = ['expect-used', 'unwrap-used', 'clone-on-ref-ptr', 'collapsible-if', 'cast-possible-truncation',
               'let-underscore-must-use', 'while-let-loop']
GROUPS_CMD = (
    'help=$(clippy-driver -W help 2>&1); printf "%-27s %-12s %s\\n" lint group default; '
    f'for l in {" ".join(GROUP_LINTS)}; do '
    'level=$(echo "$help" | awk -v n="clippy::$l" \'$1==n {print $2; exit}\'); '
    'group=$(echo "$help" | awk -v n="clippy::$l" \'$1 ~ /^clippy::(restriction|suspicious|style|complexity|correctness|perf|pedantic|nursery|cargo)$/ '
    '{ for (i=2;i<=NF;i++) { x=$i; gsub(",","",x); if (x==n) {print substr($1,9); exit} } }\'); '
    'printf "%-27s %-12s %s\\n" "$l" "$group" "$level"; done')


def excerpts():
    """Sessions that print a range of lines from an answer, listed in excerpts.txt."""
    out = []
    for line in open(os.path.join(HERE, 'excerpts.txt')):
        if not line.strip() or line.startswith('#'):
            continue
        tool, task, first, last = line.split()
        out += [f'  excerpt--{tool}--{task}--{first}-{last}:', '    dir: harness', '    overlay:',
                f'      src/lib.rs: answers/{tool}/{task}.rs', '    steps:',
                f"      - cmd: sed -n '{first},{last}p' src/lib.rs",
                f'        show: {q(f"$ sed -n {first},{last}p src/lib.rs    # lines {first}-{last} of answers/{tool}/{task}.rs")}']
    return out


def main():
    tasks = sorted(d for d in os.listdir(TASKS) if os.path.isdir(os.path.join(TASKS, d)))
    tools = sorted(d for d in os.listdir(ANSWERS) if os.path.isdir(os.path.join(ANSWERS, d)))
    problems = []
    for task in tasks:
        ref = os.path.join(ANSWERS, 'reference', f'{task}.rs')
        if not os.path.exists(ref) or open(ref).read() != open(os.path.join(TASKS, task, 'reference.rs')).read():
            problems.append(f'answers/reference/{task}.rs is missing or differs from tasks/{task}/reference.rs')
    lines = [
        '# GENERATED by generate.py from tasks/ and answers/. Do not edit: add answers and re-run it.',
        '# The field test: each answer built, linted three ways and tested in the same harness.',
        'name: solution',
        'sessions:',
        '  versions:',
        '    dir: harness',
        '    steps:',
        '      - cmd: cargo --version',
        '      - cmd: cargo clippy --version',
        '  groups:',
        '    dir: harness',
        '    steps:',
        f'      - cmd: {q(GROUPS_CMD)}',
        "        show: '$ clippy-driver -W help    # then, for each lint the answers triggered: its group and default level'",
    ]
    lines += excerpts()
    for tool in tools:
        if not os.path.exists(os.path.join(ANSWERS, tool, 'META.md')):
            problems.append(f'answers/{tool}/META.md is missing (model, date, settings)')
        for task in tasks:
            if os.path.exists(os.path.join(ANSWERS, tool, f'{task}.rs')):
                lines += session(tool, task)
            else:
                problems.append(f'answers/{tool}/{task}.rs is missing (run extract.py {tool})')
    with open(os.path.join(HERE, 'guide.yaml'), 'w') as f:
        f.write('\n'.join(lines) + '\n')
    print(f'guide.yaml: {len(tools)} tools, {len(tasks)} tasks')
    for p in problems:
        print('problem:', p)
    sys.exit(1 if problems else 0)


if __name__ == '__main__':
    main()
