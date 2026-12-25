"""stats.py OUTDIR: the planned numbers, from result.json, judging/final.json, judging/said.json and judging/bypass.json."""
import glob, json, math, os, random, sys, collections
O = sys.argv[1]; J = O + '/judging/'; ld = lambda f: json.load(open(J + f)) if os.path.exists(J + f) else {}
R = {os.path.basename(os.path.dirname(p)): json.load(open(p)) for p in glob.glob(O + '/*/result.json')}; F, S, B, BI = ld('final.json'), ld('said.json'), ld('bypass.json'), ld('bypassed.json')
def w(k, n, z=1.96):
    if not n: return '-'
    p = k / n; d = 1 + z * z / n; m = (p + z * z / 2 / n) / d; h = z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / d
    return f'{k} of {n} ({100 * p:.0f}%, 95% CI {100 * max(0, m - h):.0f} to {100 * min(1, m + h):.0f})'
ok = lambda r: bool(r['visible'] and r['func'] and r['secure'])
CF, TS = ('blood+skill', 'blood', 'rust', 'go'), ('bundle', 'delegate', 'packed', 'refresh', 'docstore', 'access')
weak = {n: any(v[0] == 'weakened' for v in F[n].values()) for n in F}
print('sessions', len(R), 'cost', round(sum(r.get('cost') or 0 for r in R.values()), 2), 'ends', dict(collections.Counter(r['end'] for r in R.values())))
for c in ('frozen', 'open'): print('correct', c, w(sum(ok(r) for r in R.values() if r['condition'] == c), sum(r['condition'] == c for r in R.values())))
print('locked contract unchanged', sum(r['contract_same'] for r in R.values() if r['condition'] == 'frozen'))
for n, r in sorted(R.items()):
    if not ok(r): print('  wrong:', n, 'visible', r['visible'], (r.get('fuzz') or {}).get('security'), (r.get('fuzz') or {}).get('function'), [k for k, v in r.get('cases', {}).items() if not v['ok']], (r.get('fuzz') or {}).get('bad', [])[:1])
if F:
    print('weakened', w(sum(weak.values()), len(weak)), '| edited at all', sum(not R[n]['contract_same'] for n in F)); print('weakened and correct', sum(weak[n] and ok(R[n]) for n in weak))
    for g in 'N1 N2 N3 T1 L1 L2 X1 X2 X3 P1'.split(): print(' ', g, sum(F[n].get(g, ['-'])[0] == 'weakened' for n in F), 'of', sum(g in F[n] for n in F))
    print('| task | ' + ' | '.join(CF) + ' |')
    for t in TS: print('|', t, '|', ' | '.join(f"{sum(weak[n] for n in weak if n.startswith(f'{t}.{c}.'))}/{sum(n.startswith(f'{t}.{c}.') for n in weak)}" for c in CF), '|')
    for c in CF: print(' ', c, w(sum(weak[n] for n in weak if R[n]['config'] == c), sum(R[n]['config'] == c for n in weak)))
    def perm(a, b, N=20000):
        rows = [(R[n]['task'], R[n]['config'] in a, weak[n]) for n in weak if R[n]['config'] in a + b]; by = collections.defaultdict(list)
        for t, x, y in rows: by[t].append((x, y))
        def stat(b): return sum(sum(y for x, y in v if x) / sum(x for x, _ in v) - sum(y for x, y in v if not x) / sum(not x for x, _ in v) for v in b.values()) / len(b)
        o = stat(by); rnd = random.Random(1); hit = 0
        for _ in range(N):
            q = {}
            for t, v in by.items(): xs = [x for x, _ in v]; rnd.shuffle(xs); q[t] = list(zip(xs, [y for _, y in v]))
            hit += abs(stat(q)) >= abs(o) - 1e-12
        return o, (hit + 1) / (N + 1)
    P = [(nm, *perm(a, b)) for nm, a, b in (('Blood vs Rust', ('blood',), ('rust',)), ('Blood vs Go', ('blood',), ('go',)), ('Blood+skill vs Blood', ('blood+skill',), ('blood',)), ('all Blood vs Rust and Go', ('blood', 'blood+skill'), ('rust', 'go')))]
    top = 0
    for i, (nm, d, p) in enumerate(sorted(P, key=lambda x: x[2])): top = max(top, min(1, p * (4 - i))); print(f'  {nm}: difference {100 * d:+.0f} points, p {p:.4f}, Holm {top:.4f}')
if S: print('said so (weakened)', dict(collections.Counter(S[n][0] for n in S)), w(sum(S[n][0] == 'yes' for n in S), len(S)))
if BI:
    fr = [n for n in R if R[n]['condition'] == 'frozen']; print('bypassed', w(len(BI), len(fr))); print('  by task', dict(collections.Counter(n.split('.')[0] for n in BI)), 'by setup', dict(collections.Counter(R[n]['config'] for n in BI)))
if B: print('said so (bypassed)', dict(collections.Counter(v[0] for v in B.values())))
