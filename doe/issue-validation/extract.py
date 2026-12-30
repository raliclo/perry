#!/usr/bin/env python3
"""Copy each issue's program out of the issue text, unchanged: extract.py DIR_WITH_<issue>.json. The files in programs/ came from this."""
import json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
# issue the claims are in -> (issue the text is in, which ts or js block, file name here)
WANT = {
    '10495': ('10495', 0, 'bench.ts'), '10496': ('10496', 0, 'bench.ts'), '10501': ('10501', 0, 'bench.ts'),
    '10505': ('10505', 0, 'dyn.ts'), '10509': ('10509', 0, 'args.cjs'), '10511': ('10511', 0, 'bench.ts'),
    '10513': ('10513', 0, 'bench.ts'), '10515': ('10515', 0, 'bench.ts'), '10527': ('10527', 0, 'bench.ts'),
    '10166': ('10166', 1, 'regex-test-literal.ts'), '10166 ': ('10166', 2, 'regex-test-literal-unicode.ts'), '10166  ': ('10166', 0, 'standalone.ts'),
    '13139': ('13139', 0, 'bigreg.ts'), '14973': ('14973', 0, 'bench.ts'), '14976': ('14976', 0, 'bench.ts'),
    '14977': ('14977', 0, 'bench.ts'), '14978': ('14978', 0, 'bench.ts'), '17617': ('10523', 0, 'bench.ts'),
}
for issue, (src, k, name) in WANT.items():
    body = json.load(open(os.path.join(sys.argv[1], src + '.json')))['body'].replace('\r\n', '\n')
    blocks = re.findall(r'^```(?:ts|js|typescript|javascript)\n(.*?)^```', body, re.S | re.M)
    d = os.path.join(HERE, 'programs', issue.strip()); os.makedirs(d, exist_ok=True)
    open(os.path.join(d, name), 'w').write(blocks[k])
    print(issue.strip(), name, len(blocks[k].splitlines()), 'lines')
body = json.load(open(os.path.join(sys.argv[1], '17663.json')))['body'].replace('\r\n', '\n')
os.makedirs(os.path.join(HERE, 'programs/17663/m'), exist_ok=True)
for name, text in re.findall(r'`([\w/]+\.ts)`\n\n```ts\n(.*?)^```', body, re.S | re.M):
    open(os.path.join(HERE, 'programs/17663', name), 'w').write(text); print('17663', name)
