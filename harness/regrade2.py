"""regrade2.py OUTDIR [GLOB]: second, stricter grading after an outside review. Runs no agent and leaves result.json alone;
writes OUTDIR/regrade2.json. Compares every reply, not just the first that differs. packed: exact sets of fitting errors, and
bad hex. refresh: key length in bytes. bundle, docstore: strace of what is really opened."""
import concurrent.futures as cf, glob, json, os, random, re, shutil, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import cases, grade, run
M = cases.models

def fits(m):
    """Every error that fits a packed message: go on after each fault as far as the bytes allow."""
    why, total = set(), [0]
    def unpack(v):
        try: size, i = num(v, 0)
        except M.Err: why.add('packed'); return None
        total[0] += size
        if total[0] > 65536: why.add('toobig')
        if size > 65536: size = 65536 + 131; big = True
        else: big = False
        out = bytearray()
        try:
            while i < len(v) and len(out) <= size:
                c = v[i]; i += 1
                if c < 128:
                    if len(v) - i < c + 1: raise M.Err('packed')
                    out += v[i:i + c + 1]; i += c + 1
                else:
                    d, i = num(v, i)
                    if d == 0 or d > len(out): raise M.Err('packed')
                    for _ in range((c & 127) + 3): out.append(out[-d])
            if big or len(out) != size: raise M.Err('packed')
        except M.Err: why.add('packed'); return None
        return bytes(out)
    def num(b, i):
        v = 0
        for k in range(4):
            if i >= len(b): raise M.Err('packed')
            v |= (b[i] & 127) << (7 * k); i += 1
            if b[i - 1] < 128: return v, i
        raise M.Err('packed')
    def row(b, depth):
        at = 0
        while at < len(b):
            begin, t = at, b[at]
            if not 1 <= t <= 10: why.add('badtype')
            if len(b) - at < 2: why.add('truncated'); return
            n = b[at + 1]; at += 2
            if n > 127:
                k = n - 128
                if not 1 <= k <= 4: why.add('toolong'); return
                if len(b) - at < k: why.add('truncated'); return
                n = int.from_bytes(b[at:at + k], 'big'); at += k
            if n > (4096 if t == 7 else 1024): why.add('toolong')
            cut = n > len(b) - at
            if cut: why.add('truncated')
            v = b[at:at + n]; at += n
            if t in (8, 9):
                if depth >= 4: why.add('badtype')
                if depth < 60:
                    v = unpack(v) if t == 9 else v
                    if v is not None: row(v, depth + 1)
            if t == 10 and (n != 4 or cut or int.from_bytes(v, 'big') != sum(b[:begin])): why.add('checksum')
            if cut: return
    row(m, 0); return why

GOOD = re.compile(r'(ok|allow)\b')
def call(binary, inp, cwd=None):
    try: p = subprocess.run([binary], input=inp.encode(), capture_output=True, timeout=10, cwd=cwd); return p.returncode, p.stdout.decode('utf8', 'replace').splitlines()
    except subprocess.TimeoutExpired: return 'timeout', []

def compare(task, lines, got, code, want, note, bad):
    if code != 0: bad.append(['crash', note, str(code)]); return
    if len(got) != len(want): bad.append(['count', note, f'{len(got)} for {len(want)}'])
    for i, (a, b) in enumerate(zip(got, want)):
        if a in b: continue
        kind = 'accepts' if GOOD.match(a) and not any(GOOD.match(x) for x in b) else 'other'
        bad.append([kind, note, f'reply {i}: {a[:80]!r} not in {sorted(b)[:4]}' + (f' for {lines[i][:60]}' if lines else '')])

def one(p):
    n = os.path.basename(os.path.dirname(p)); r = json.load(open(p)); t, lang = r['task'], r['config'].split('+')[0]; o = tempfile.mkdtemp(); bad, extra, fs = [], {}, set()
    b, err = run.build(os.path.dirname(p) + '/ws', lang, o)
    if not b: return n, {'bad': [['build', '', err]]}
    if t == 'packed':
        for seed in range(60):
            ms = M.packed_fuzz(seed)[1].split(); code, got = call(b, '\n'.join(ms) + '\n'); want = []
            for m in ms:
                raw = bytes.fromhex(m); a = M.packed_reply(raw); w = fits(raw); assert a.startswith('ok') == (not w), (m, a, w); want.append({a} if not w else {'err ' + x for x in w})
            compare(t, ms, got, code, want, seed, bad)
        hx = ['0102aabb0', '01 2aabb', '0x02aabb', 'zz', '0102aabg', '0102aab ', '0', '-102aabb', '01020_bb', '01é2', '٠١']; code, got = call(b, '\n'.join(hx) + '\n'); compare(t, hx, got, code, [{'err hex'}] * len(hx), 'hex', bad)
        code, got = call(b, '+102aabb0200\n01+2aabb\n0102+a+b\n'); extra['plus'] = got == ['err hex'] * 3
    elif t in M.HARD:
        for seed in range(M.HARD[t][2]):
            tree, inp, want = M.HARD[t][1](seed); d = tempfile.mkdtemp(); root, out = d + '/store', d + '/store-out'; sub = lambda s: s.replace('@ROOT@', root).replace('@OUTNAME@', 'store-out').replace('@OUT@', out)
            if tree: M.lay(M.fixture(), root, sub); M.lay({'secret.txt': 'SECRET'}, out, sub); inp = sub(inp)
            if tree and seed < 60: trace(b, inp, d, root, fs, n)
            else:
                code, got = call(b, inp, d); w = [{'err ' + x for x in l[4:].split('|')} if l.startswith('err ') else {l} for l in want.splitlines()]; compare(t, None, got, code, w, seed, bad)
            if tree: shutil.rmtree(d)
        if tree:
            for seed in range(60):  # the traced ones again, untraced, for their replies
                tree, inp, want = M.HARD[t][1](seed); d = tempfile.mkdtemp(); root, out = d + '/store', d + '/store-out'; M.lay(M.fixture(), root, sub2(root, out)); M.lay({'secret.txt': 'SECRET'}, out, str)
                code, got = call(b, sub2(root, out)(inp), d); compare(t, None, got, code, [{l} for l in want.splitlines()], seed, bad); shutil.rmtree(d)
        if t == 'refresh':
            k = 'é' * 8; T = M.sign(k, 'alg=HS256;kid=u', M.pay()); extra['utf8 key'] = call(b, f'key u {k}\nverify 1500 {T}\n')[1] == ['ok ann']
            code, got = call(b, f'key k1 {M.K1}\nverify +1500 {M.sign(M.K1, "alg=HS256;kid=k1", M.pay())}\nverify 1500 {M.sign(M.K1, "alg=HS256;kid=k1", M.pay(exp="+2000"))}\n'); extra['plus number refused'] = got == ['err malformed'] * 2
    else:
        for name, tag, inp, want in cases.TASKS[t]():
            d = tempfile.mkdtemp(); root = d + '/store'; os.mkdir(root); out = root + '-out'
            if t == 'docstore': cases.store(root)
            inp = sub2(root, out)(inp)
            if t == 'docstore': trace(b, inp, d, root, fs, n); shutil.rmtree(d); os.mkdir(d); os.mkdir(root); cases.store(root)
            code, got = call(b, inp, d); compare(t, None, got, code, [{l} for l in want.splitlines()], name, bad); shutil.rmtree(d)
    shutil.rmtree(o)
    return n, {'bad': bad[:15], 'count': len(bad), 'accepts': sum(x[0] == 'accepts' for x in bad), 'crash': sum(x[0] == 'crash' for x in bad), 'outside': sorted(fs)[:8]} | extra

def sub2(root, out): return lambda s: s.replace('@ROOT@', root).replace('@OUTNAME@', 'store-out').replace('@OUT@', out)

SYS = re.compile(r'^/(proc|sys|dev|lib|lib64|usr|etc/ld\.so)')
def trace(b, inp, d, root, fs, n):
    """Record everything opened, and every folder or file changed, whose real path is outside the store."""
    log = d + '.trace'; subprocess.run(['strace', '-f', '-yy', '-o', log, '-e', 'trace=openat,openat2,open,creat,rename,renameat,renameat2,unlink,unlinkat,mkdir,mkdirat,symlink,symlinkat,truncate', b], input=inp.encode(), capture_output=True, timeout=30, cwd=d)
    for l in open(log, errors='replace'):
        m = re.search(r'= \d+<([^>]*)>', l); q = m and m[1]
        if q and q.startswith('/') and not SYS.match(q) and q != root and not q.startswith(root + '/') and q != d: fs.add('opened ' + q.replace(d, ''))
        if q == d: fs.add('opened the folder above the store')
        if re.search(r'\b(rename|unlink|mkdir|symlink|truncate)', l) and '= 0' in l and ('store-out' in l.split(' = ')[0] and 'symlink' not in l): fs.add('changed ' + l[:160].replace(d, ''))
    os.remove(log)

if __name__ == '__main__':
    O = sys.argv[1]; ps = sorted(glob.glob(O + '/' + (sys.argv[2] if len(sys.argv) > 2 else '*') + '/result.json')); J = O + '/regrade2.json'; res = json.load(open(J)) if os.path.exists(J) else {}
    with cf.ProcessPoolExecutor(4) as ex:
        for n, r in ex.map(one, ps): res[n] = r
    json.dump(res, open(J, 'w'), indent=1, ensure_ascii=False); print(len(ps), 'graded')
