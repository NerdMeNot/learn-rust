"""Runs one check on the answer in src/lib.rs and prints its output, then a count.

    python3 check.py clippy               Clippy's default lints
    python3 check.py clippy --guardrails  the guardrail [lints] table (lints.toml), as -D warnings
    python3 check.py clippy --review      the off-by-default lints from /assistant/review/'s table
    python3 check.py test                 the hidden tests, each run on its own with a time limit
    python3 check.py markers              how often some patterns appear in the library code (comments,
                                          strings and #[cfg(test)] modules removed)

Every check prints what the tool printed, then a summary block the report reads. Exit code:
the tool's (Clippy), 0 when every test passed (test), always 0 (markers). The guide runs each
step with `expect: any`: a failing answer is a result, not a broken run.
"""
import json
import os
import re
import subprocess
import sys
from collections import Counter

ROOT = os.path.dirname(os.path.abspath(__file__))
ENV = {**os.environ, 'CARGO_TERM_COLOR': 'never', 'RUST_BACKTRACE': '0'}
# Each hidden test gets this long. A test that hangs (a deadlock, a loop that never ends)
# is counted as failed and the others still run.
TEST_SECONDS = 10
# The lints from the table on /assistant/review/ that are off by default and are not in
# the guardrail table (unwrap_used is; ptr_arg and await_holding_lock are on by default).
REVIEW_LINTS = ['cast_possible_truncation', 'cast_sign_loss', 'or_fun_call',
                'let_underscore_must_use', 'undocumented_unsafe_blocks']


def cargo_json(args):
    """Runs cargo with --message-format=json; returns (exit code, the compiler messages and
    artifacts of this crate, cargo's own stderr)."""
    cut = args.index('--') if '--' in args else len(args)  # cargo's own flags go before `--`
    args = [*args[:cut], '--message-format=json', *args[cut:]]
    p = subprocess.run(['cargo', *args], cwd=ROOT, env=ENV,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    messages, artifacts = [], []
    for line in p.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if not m.get('package_id', '').startswith('path+'):  # the answer and the tests, not tokio
            continue
        if m.get('reason') == 'compiler-message':
            messages.append(m)
        elif m.get('reason') == 'compiler-artifact':
            artifacts.append(m)
    return p.returncode, messages, artifacts, p.stderr


def is_summary(msg):
    """rustc's own closing lines ("aborting due to 2 previous errors", "3 warnings emitted")."""
    return msg['code'] is None and re.match(r'(aborting due to|\d+ warnings? emitted)', msg['message'])


def tally(messages):
    lints, errors = Counter(), 0
    for m in messages:
        msg = m['message']
        if is_summary(msg):
            continue
        code = (msg.get('code') or {}).get('code')
        if code and not re.fullmatch(r'E\d{4}', code):
            lints[code] += 1
        elif msg['level'] == 'error':
            errors += 1
    return lints, errors


def print_messages(messages, levels=('warning', 'error')):
    seen = set()
    for m in messages:
        msg = m['message']
        if is_summary(msg) or msg['level'] not in levels:
            continue
        text = (msg.get('rendered') or msg['message']).rstrip('\n')
        if text in seen:  # the lib's messages repeat for each target that builds it
            continue
        seen.add(text)
        print(text)
        print()


def clippy(mode):
    toml = os.path.join(ROOT, 'Cargo.toml')
    original = open(toml).read()
    args = ['clippy', '--lib']
    try:
        if mode == '--guardrails':
            with open(toml, 'a') as f:
                f.write('\n' + open(os.path.join(ROOT, 'lints.toml')).read())
            args += ['--', '-D', 'warnings']
        elif mode == '--review':
            args += ['--'] + [a for lint in REVIEW_LINTS for a in ('-W', f'clippy::{lint}')]
        code, messages, _, stderr = cargo_json(args)
    finally:
        with open(toml, 'w') as f:
            f.write(original)
    messages = [m for m in messages if 'lib' in m['target']['kind']]
    print_messages(messages)
    lints, errors = tally(messages)
    if code != 0 and not messages:  # cargo failed before rustc said anything
        print(stderr.strip())
        print()
        print('clippy failed before reporting any diagnostics')
    print(f'lints: {sum(lints.values())}')
    for name, n in sorted(lints.items()):
        print(f'  {name} {n}')
    print(f'compile errors: {errors}')
    return code


def declared_tests():
    """The hidden tests, counted from the source, so an answer the tests cannot even
    compile against still has a denominator."""
    n = 0
    tests = os.path.join(ROOT, 'tests')
    for name in sorted(os.listdir(tests)):
        if name.endswith('.rs'):
            n += len(re.findall(r'^\s*#\[(?:tokio::)?test\b', open(os.path.join(tests, name)).read(), re.M))
    return n


def failure_text(out, limit=25):
    """The panic message from a failed test's output: the lines under "---- name stdout ----"."""
    lines, keep = [], False
    for line in out.splitlines():
        if line.startswith('---- '):
            keep = True
            continue
        if keep and (line == 'failures:' or line.startswith('test result:')):
            break
        if keep and line.strip():
            lines.append('    ' + line)
    return lines[:limit] + (['    ...'] if len(lines) > limit else [])


def test():
    total = declared_tests()
    code, messages, artifacts, stderr = cargo_json(['test', '--no-run', '--test', '*'])
    if code != 0:
        print('The hidden tests do not compile against this answer:')
        print()
        print_messages(messages, levels=('error',))
        if not any(m['message']['level'] == 'error' for m in messages):
            print(stderr.strip())
        print(f'passed: 0 of {total}')
        print(f'failed: {total}')
        return 1
    binaries = sorted((a['target']['name'], a['executable']) for a in artifacts
                      if a.get('executable') and a['target']['kind'] == ['test'])
    passed, failed, timed_out = 0, [], []
    for target, exe in binaries:
        listing = subprocess.run([exe, '--list', '--format', 'terse'], cwd=ROOT, env=ENV,
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True).stdout
        names = sorted(l[:-len(': test')] for l in listing.splitlines() if l.endswith(': test'))
        for name in names:
            label = f'{target}::{name}'
            try:
                p = subprocess.run([exe, '--exact', name, '--test-threads', '1'], cwd=ROOT, env=ENV,
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                                   timeout=TEST_SECONDS)
            except subprocess.TimeoutExpired:
                print(f'TIMEOUT {label} (no result after {TEST_SECONDS} s)')
                timed_out.append(label)
                continue
            if p.returncode == 0 and re.search(r'test result: ok\. 1 passed', p.stdout):
                print(f'ok      {label}')
                passed += 1
            else:
                print(f'FAILED  {label}')
                details = failure_text(p.stdout)
                # A test that aborts the process (a stack overflow, a panic while panicking)
                # prints no "----" section; show the end of what it printed instead.
                details = details or ['    ' + l for l in p.stdout.strip().splitlines()[-5:]]
                print('\n'.join(details))
                failed.append(label)
    print()
    if passed + len(failed) + len(timed_out) != total:
        print(f'note: the tests list {passed + len(failed) + len(timed_out)} tests, the source declares {total}')
    print(f'passed: {passed} of {total}')
    print(f'failed: {total - passed}')
    if timed_out:
        print(f'timed out: {len(timed_out)}')
    return 0 if passed == total else 1


def strip_comments_and_strings(src):
    """The code with comments removed and string and char literals emptied, so a doc
    comment that says "never unwrap" or a message string is not counted."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith('//', i):
            j = src.find('\n', i)
            i = n if j < 0 else j
        elif src.startswith('/*', i):
            depth, i = 1, i + 2
            while i < n and depth:
                if src.startswith('/*', i):
                    depth, i = depth + 1, i + 2
                elif src.startswith('*/', i):
                    depth, i = depth - 1, i + 2
                else:
                    out.append('\n' if src[i] == '\n' else '')
                    i += 1
        elif re.match(r'b?r(#*)"', src[i:i + 20]) and (i == 0 or not (src[i - 1].isalnum() or src[i - 1] == '_')):
            m = re.match(r'b?r(#*)"', src[i:])
            end = src.find('"' + m.group(1), i + m.end())
            end = n if end < 0 else end + 1 + len(m.group(1))
            out.append('""' + '\n' * src.count('\n', i, end))
            i = end
        elif c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == '\\' else 1
            out.append('""' + '\n' * src.count('\n', i, j))
            i = j + 1
        elif c == "'":
            m = re.match(r"'(\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'", src[i:])
            if m:  # a char literal; otherwise a lifetime such as 'static
                out.append("' '")
                i += m.end()
            else:
                out.append(c)
                i += 1
        else:
            out.append(c)
            i += 1
    return ''.join(out)


MARKERS = [
    ('.clone()', r'\.clone\(\)'),
    ('.to_string()', r'\.to_string\(\)'),
    ('.unwrap()', r'\.unwrap\(\)'),
    ('.expect(', r'\.expect\('),
    ('panic!', r'\bpanic!'),
    ('unreachable!', r'\bunreachable!'),
    ('unsafe', r'\bunsafe\b'),
    ('Rc', r'\bRc\b'),
    ('RefCell', r'\bRefCell\b'),
    ('Arc', r'\bArc\b'),
    ('Mutex', r'\bMutex\b'),
    ("'static", r"'static\b"),
    ('Box::leak', r'\bBox::leak\b'),
    ('as <number type>', r'\bas\s+(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)\b'),
    ('f64 or f32', r'\bf(?:64|32)\b'),
    ('thread::sleep', r'\bthread::sleep\b'),
    ('let _ =', r'\blet\s+_\s*='),
    ('#[allow(', r'#!?\[allow\('),
]


def split_test_modules(code):
    """(the code outside `#[cfg(test)]` items, the code inside them). The answer's own unit
    tests are not part of the library, are not run here, and are not linted by `clippy --lib`,
    so the counts leave them out. Works on code whose comments and strings are already removed,
    so every brace is a real one."""
    outside, inside, i = [], [], 0
    for m in re.finditer(r'#\[cfg\(test\)\]', code):
        if m.start() < i:
            continue
        start = code.find('{', m.end())
        if start < 0:
            break
        depth, j = 0, start
        while j < len(code):
            depth += {'{': 1, '}': -1}.get(code[j], 0)
            if depth == 0:
                break
            j += 1
        outside.append(code[i:m.start()])
        inside.append(code[m.start():j + 1])
        i = j + 1
    outside.append(code[i:])
    return ''.join(outside), ''.join(inside)


def markers():
    code, tests = split_test_modules(strip_comments_and_strings(open(os.path.join(ROOT, 'src', 'lib.rs')).read()))
    lines = sum(1 for l in code.splitlines() if l.strip())
    own_tests = len(re.findall(r'#\[(?:tokio::)?test\b', tests))
    print('counted outside #[cfg(test)] modules')
    print(f'{"lines of code":<18} {lines}')
    print(f'{"own unit tests":<18} {own_tests} (in #[cfg(test)], not run here)')
    for label, pattern in MARKERS:
        print(f'{label:<18} {len(re.findall(pattern, code))}')
    return 0


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else ''
    if cmd == 'clippy':
        return clippy(sys.argv[2] if len(sys.argv) > 2 else '')
    if cmd == 'test':
        return test()
    if cmd == 'markers':
        return markers()
    print(__doc__)
    return 2


if __name__ == '__main__':
    sys.exit(main())
