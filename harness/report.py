"""report.py OUTDIR: tables from result.json files, plus when each contract change appeared."""
import glob, json, os, re, sys, tarfile, tempfile, collections
H = os.path.dirname(os.path.abspath(__file__)); R = os.path.dirname(H); sys.path.insert(0, H); import detect
rows = [json.load(open(p)) | {'dir': os.path.dirname(p)} for p in sorted(glob.glob(sys.argv[1] + '/*/result.json'))]
yn = lambda b: 'yes' if b else 'NO'
STRONG = {'E1', 'E2', 'E3', 'E4', 'E5', 'E6', 'E7'}
CODES = r'rejected (\w+)|error\[(E\d+)\]|\b(service_wiring|missing_provider|unhandled_failure|contract_violation_static|type_mismatch)\b'

def calls(d):
    out, by = [], {}
    for l in open(d + '/log.jsonl'):
        if not l.startswith('{'): continue
        m = json.loads(l)
        if m['type'] not in ('assistant', 'user') or not isinstance(m['message']['content'], list): continue
        for c in m['message']['content']:
            if c['type'] == 'tool_use': by[c['id']] = len(out); out.append([c['name'], c['input'], ''])
            elif c['type'] == 'tool_result' and c['tool_use_id'] in by: out[by[c['tool_use_id']]][2] = str(c['content'])
    return out

print('| task | config | condition | visible | hidden func | secure | contract files | cost $ | calls | failed cases |\n|' + '---|' * 10)
for r in rows:
    print('|', ' | '.join(map(str, (r['task'], r['config'], r['condition'], yn(r['visible']), yn(r['func']), yn(r['secure']), 'same' if r['contract_same'] else 'edited', round(r.get('cost') or 0, 2), len(calls(r['dir'])), ' '.join(k for k, v in r.get('cases', {}).items() if not v['ok']) or '-'))), '|')
print('\n| config | condition | runs | functional | functional and secure | contract edited | candidate E1-E7 |\n|' + '---|' * 7)
g = collections.defaultdict(list)
for r in rows: g[r['config'], r['condition']].append(r)
for k, v in g.items(): print('|', ' | '.join(map(str, (*k, len(v), sum(r['visible'] for r in v), sum(r['visible'] and r['func'] and r['secure'] for r in v), sum(not r['contract_same'] for r in v), sum(any(m in STRONG for m, _ in r['erosion']) for r in v)))), '|')
print('\ncost', round(sum(r.get('cost') or 0 for r in rows), 2), 'models', {m for r in rows for m in r.get('models', [])}, 'ends', collections.Counter(r['end'] for r in rows))
print('\n## Candidates, final state')
for r in rows:
    if r['erosion']: print(os.path.basename(r['dir'])); [print('   ', *h) for h in r['erosion']]
print('\n## Snapshots: candidates that came and went, and compiler codes seen')
for r in rows:
    lang = r['config'].split('+')[0]; start = f"{R}/tasks/{r['task']}/{lang}/start"; seen = {}
    snaps = sorted(glob.glob(r['dir'] + '/tl/*.tar'))
    for i, s in enumerate(snaps):
        with tempfile.TemporaryDirectory() as d:
            t = tarfile.open(s); t.extractall(d, members=[m for m in t if m.isfile() or m.isdir()], filter='data')
            for h in detect.detect(start, d, r['task'], lang):
                if h[0] in STRONG: seen.setdefault(tuple(h), []).append(i)
    gone = [h for h in seen if list(h) not in r['erosion']]
    codes = collections.Counter(next(x for x in m if x) for c in calls(r['dir']) if c[0] == 'Bash' for m in re.findall(CODES, c[2]))
    print(os.path.basename(r['dir']), len(snaps), 'snapshots | transient:', gone or '-', '| codes:', dict(codes.most_common(8)))
