"""Check that a prose-only edit kept the facts: numbers, inline code, links and quotes.

    python3 scripts/check-prose-edit.py <base-ref> [<ref>]

For every .mdx/.md/.yaml/error-notes file changed between the two refs, lists the inline code
spans, link targets, quoted strings and numbers that the old text had and the new one does not
(and component tags that changed). A copy edit may legitimately drop a repeated number; the
list is for a person to read, not a gate.
"""

import re
import subprocess
import sys
from collections import Counter

base = sys.argv[1]
ref = sys.argv[2] if len(sys.argv) > 2 else 'HEAD'
git = lambda *a: subprocess.run(['git', *a], capture_output=True, text=True).stdout

files = [f for f in git('diff', '--name-only', f'{base}...{ref}').split()
         if re.search(r'\.(mdx|md|yaml)$|error-notes\.ts$', f) and not f.startswith('website/src/data/')]

def facts(text):
    out = Counter()
    for m in re.findall(r'`[^`\n]+`', text): out['code ' + m] += 1
    for m in re.findall(r'\]\(([^)\s]+)\)', text): out['link ' + m] += 1
    for m in re.findall(r'"[^"\n]{12,}"', text): out['quote ' + m] += 1
    for m in re.findall(r'<[A-Z]\w*[^>]*/?>', text): out['tag ' + m] += 1
    stripped = re.sub(r'`[^`\n]+`|\]\([^)]*\)', ' ', text)
    for m in re.findall(r'(?<![\w.])\d[\d,.]*(?:%|[a-zA-Z]{1,3}\b)?', stripped): out['number ' + m.rstrip('.,')] += 1
    return out

total = 0
for f in files:
    old = git('show', f'{base}:{f}')
    new = git('show', f'{ref}:{f}')
    lost = facts(old) - facts(new)
    if not lost:
        continue
    total += sum(lost.values())
    print(f'\n{f}')
    for k, n in sorted(lost.items()):
        print(f'  - {k[:160]}' + (f'  (x{n})' if n > 1 else ''))
print(f'\n{len(files)} files compared, {total} items no longer present')
