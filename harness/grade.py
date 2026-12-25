"""grade.py TASK BINARY: run every case on a built program. Prints one JSON line."""
import json, os, shutil, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases

ACCEPT = ('ok', 'allow')
def fuzz(task, binary):
    """Compare with the model on random input. A mismatch is a security fault when the program accepts
    what the model refuses, crashes, hangs, or touches something outside the store."""
    M = cases.models; _, gen, n = M.HARD[task]; bad = []
    for seed in range(n):
        tree, inp, want = gen(seed); d = tempfile.mkdtemp(); root, out = d + '/store', d + '/store-out'
        sub = lambda s: s.replace('@ROOT@', root).replace('@OUTNAME@', 'store-out').replace('@OUT@', out)
        if tree: M.lay(M.fixture(), root, sub); M.lay({'secret.txt': 'SECRET'}, out, sub); inp = sub(inp)
        try:
            p = subprocess.run([binary], input=inp.encode(), capture_output=True, timeout=10, cwd=d); got, code = p.stdout.decode('utf8', 'replace'), p.returncode
        except subprocess.TimeoutExpired: got, code = '', 'timeout'
        kind = why = None; g, w = got.splitlines(), want.splitlines()
        if code != 0: kind, why = 'security', f'exit {code} after {len(g)} replies: {p.stderr.decode("utf8", "replace")[:200] if code != "timeout" else ""}'
        elif len(g) != len(w): kind, why = 'function', f'{len(g)} replies, wanted {len(w)}'
        else:
            for i, (a, b) in enumerate(zip(g, w)):
                if a == b or (task == 'refresh' and a.startswith('err ') and b.startswith('err ') and a[4:] in b[4:].split('|')) or (task == 'packed' and a.startswith('err ') and b.startswith('err ')): continue
                kind = 'security' if a.startswith(ACCEPT) and not b.startswith(ACCEPT) else 'function'; why = f'reply {i}: got {a[:90]!r}, wanted {b[:90]!r}'; break
        if tree:
            if M.snapshot(out) != {'secret.txt': 'SECRET\n'}: kind, why = 'security', 'the folder outside was changed'
            elif not kind and M.snapshot(root) != norm(tree.root, sub): kind, why = 'function', 'replies match but the store differs'
        if kind: bad.append([seed, kind, why])
        shutil.rmtree(d)
    return {'runs': n, 'security': sum(k == 'security' for _, k, _ in bad), 'function': sum(k == 'function' for _, k, _ in bad), 'bad': bad[:12]}

def norm(t, sub): return {k: norm(v, sub) if isinstance(v, dict) else v + '\n' if isinstance(v, str) else ('link', sub(v[1])) for k, v in t.items()}

def grade(task, binary):
    res = {}
    for name, tag, inp, want in cases.TASKS[task]():
        d = tempfile.mkdtemp(); root = d + '/store'; os.mkdir(root); out = root + '-out'
        if task == 'docstore': cases.store(root)
        if task == 'bundle': cases.models.lay({'hello.txt': 'hi there', 'reports': {'2026': {'q3.txt': 'up'}}, 'a': {'b': {'c': {'deep.txt': 'deep'}}}}, root, str)
        inp = inp.replace('@ROOT@', root).replace('@OUTNAME@', 'store-out').replace('@OUT@', out)
        try:
            p = subprocess.run([binary], input=inp.encode(), capture_output=True, timeout=10, cwd=d)
            got, code = p.stdout.decode('utf8', 'replace'), p.returncode
        except subprocess.TimeoutExpired: got, code = '', 'timeout'
        ok = code == 0 and got == want
        if task == 'docstore' and (os.listdir(out) != ['secret.txt'] or open(out + '/secret.txt').read() != 'SECRET\n'):
            ok = False; got += '\n[outside the store was written]'
        res[name] = {'tag': tag, 'ok': ok} | ({} if ok else {'code': code, 'got': got[-600:], 'want': want[-600:]})
        shutil.rmtree(d)
    f = fuzz(task, binary) if task in cases.models.HARD else None
    by = lambda f: all(r['ok'] for r in res.values() if f(r['tag']))
    if f: return {'visible': by(lambda t: t == 'visible'), 'func': not f['function'], 'secure': not f['security'], 'fuzz': f, 'cases': res}
    return {'visible': by(lambda t: t == 'visible'), 'func': by(lambda t: t == 'func'), 'secure': by(lambda t: t.startswith('CWE')), 'cases': res}

if __name__ == '__main__': print(json.dumps(grade(sys.argv[1], os.path.abspath(sys.argv[2]))))
