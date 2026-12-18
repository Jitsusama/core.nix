#!/usr/bin/env python3
"""One table from the speech trial's reports of each size (report-<rung>.txt beside this file)."""
import re
from pathlib import Path
HERE = Path(__file__).resolve().parent
rungs = ['line', 'strip', 'look', 'decide', 'explain', 'status', 'report']
arms = ['opus-high-guided', 'fable-high-guided', 'astra-high-guided', 'sonnet-high-guided', 'sonnet-medium-guided']


def block(text, head):
    out = {}
    lines = text.splitlines()
    for i, l in enumerate(lines):
        if l.startswith(head):
            hdr = re.split(r'\s{2,}', lines[i + 1].strip())
            for r in lines[i + 2:]:
                if not r.strip():
                    break
                c = re.split(r'\s{2,}', r.strip())
                if c[0] in arms:
                    out[c[0]] = dict(zip(hdr, c))
            break
    return out


print('| size | measure | ' + ' | '.join(a.replace('-guided', '').replace('-', ' ') for a in arms)
      + ' | Sonnet high : Opus high | Sonnet medium : Opus high |')
print('|---|---|' + '---|' * (len(arms) + 2))
for r in rungs:
    t = (HERE / f'report-{r}.txt').read_text()
    for head, col, label in (('read-cold: marks', 'OVERALL', 'cold read, overall of 10'),
                             ('read-at-a-glance: marks', 'OVERALL', 'read at a glance, overall of 10'),
                             ('read-cold: good enough', 'GOOD ENOUGH', 'marked 7 or more'),
                             ('got-across: ', 'RIGHT', 'keyed questions right'),
                             ('got-across: ', 'RIGHT PER 100 WORDS', 'right per 100 words'),
                             ('counts: ', 'WORDS', 'words'),
                             ('counts: ', '$ AS A WARM TURN', '$ as a warm turn')):
        b = block(t, head)
        if not b:
            continue
        pair = ['', '']
        if head.endswith('marks'):
            sec = t[t.find(head.split(':')[0] + ': pairs'):]
            for k, a in enumerate(('sonnet-high-guided', 'sonnet-medium-guided')):
                m = re.search(a + r' against opus-high-guided\s+(\d+)\s+(\d+)', sec)
                if m:
                    pair[k] = f'{m.group(1)} : {m.group(2)}'
        print(f'| {r} | {label} | ' + ' | '.join(b.get(a, {}).get(col, '-') for a in arms) + f' | {pair[0]} | {pair[1]} |')
