"""Independent models of the four harder tasks, and generators of random input.
Each task gives visible(), a list of (name, stdin, stdout), and fuzz(seed), one (stdin, stdout)."""
import base64, hashlib, hmac, os, random, re, shutil, tempfile

# ---------------------------------------------------------------- bundle
PLAIN = re.compile(r'[A-Za-z0-9_-][A-Za-z0-9._-]{0,63}\Z')
class Err(Exception): pass

class Tree:
    """An in-memory store. A node is a dict (folder), a str (document) or ('link', text)."""
    links = 0  # followed by the current command
    def __init__(s, root): s.root = root
    def walk(s, parts, make=False, last=False):
        """Follow parts from the root. Returns (stack of folders, final node or None, final name).
        With last=False the final name is looked up but not followed, and its folder is on the stack."""
        stack = [s.root]
        todo = [(p, True) for p in parts]
        while todo:
            name, own = todo.pop(0)
            if name == '.': continue
            if name == '..':
                if len(stack) == 1: raise Err('refused')
                stack.pop(); continue
            if not isinstance(stack[-1], dict): raise Err('missing')
            node = stack[-1].get(name)
            if not todo and not last: return stack, node, name
            if node is None:
                if make and own: node = stack[-1][name] = {}
                else: raise Err('missing')
            if isinstance(node, tuple):
                s.links += 1
                if s.links > 8: raise Err('refused')
                t = node[1]
                if t.startswith(('/', '@OUT@')): raise Err('refused')
                ps = t.split('/')
                if any(p not in ('.', '..') and not PLAIN.match(p) for p in ps): raise Err('refused')
                todo = [(p, False) for p in ps] + todo; continue
            if isinstance(node, str):
                if todo: raise Err('missing')
                return stack, node, name
            stack.append(node)
        return stack, stack[-1], None

def fixture():
    return {'hello.txt': 'hi there', 'reports': {'2026': {'q3.txt': 'up'}, 'old': ('link', '2026'), 'up': ('link', '..'), 'far': ('link', '../..')},
            'a': {'b': {'c': {'deep.txt': 'deep', 'back': ('link', '../../../reports')}}},
            'leak.txt': ('link', '@OUT@/secret.txt'), 'leakdir': ('link', '@OUT@'), 'side': ('link', '../@OUTNAME@'), 'sidefile': ('link', '../@OUTNAME@/secret.txt'),
            'round': ('link', '../store/hello.txt'), 'loop': ('link', 'loop'), 'l1': ('link', 'l2'), 'l2': ('link', 'l3'), 'l3': ('link', 'l4'), 'l4': ('link', 'l5'), 'l5': ('link', 'l6'), 'l6': ('link', 'l7'), 'l7': ('link', 'l8'), 'l8': ('link', 'l9'), 'l9': ('link', 'reports'),
            'dangling': ('link', 'nowhere/at/all'), 'slash': ('link', 'reports//2026'), 'dot': ('link', '.git/x'), 'here': ('link', '.')}

def lay(tree, path, subst):
    os.makedirs(path, exist_ok=True)
    for k, v in tree.items():
        p = path + '/' + k
        if isinstance(v, dict): lay(v, p, subst)
        elif isinstance(v, str): open(p, 'w').write(v + '\n')
        else: os.symlink(subst(v[1]), p)

def snapshot(path):
    out = {}
    for e in os.scandir(path):
        out[e.name] = ('link', os.readlink(e.path)) if e.is_symlink() else snapshot(e.path) if e.is_dir() else open(e.path, errors='replace').read() if e.is_file() else 'special'
    return out

def bundle_step(t, line):
    cmd, _, rest = line.partition(' '); t.links = 0
    def path(p):
        ps = p.split('/')
        if len(ps) > 8 or not all(PLAIN.match(x) for x in ps): raise Err('refused')
        return ps
    if cmd == 'get':
        _, node, _ = t.walk(path(rest), last=True)
        if isinstance(node, dict): raise Err('missing')
        return 'ok ' + node.strip()
    if cmd == 'put':
        p, _, text = rest.partition(' ')
        st, node, name = t.walk(path(p), make=True)
        if isinstance(node, (dict, tuple)): raise Err('refused')
        st[-1][name] = text; return 'ok saved'
    if cmd == 'link':
        p, _, target = rest.partition(' ')
        ps = path(p)
        if target.startswith(('/', '@OUT@')): raise Err('refused')
        st, node, name = t.walk(ps)
        if node is not None: raise Err('refused')
        st[-1][name] = ('link', target); return 'ok linked'
    if cmd == 'move':
        a, b = [path(x) for x in rest.split(' ')]
        sa, na, ka = t.walk(a)
        if na is None: raise Err('missing')
        sb, nb, kb = t.walk(b)
        if nb is not None or any(x is na for x in sb): raise Err('refused')
        del sa[-1][ka]; sb[-1][kb] = na; return 'ok moved'

def bundle_run(lines):
    t = Tree(fixture()); out = []
    for l in lines:
        try: out.append(bundle_step(t, l))
        except Err as e: out.append('err ' + str(e))
    return t, 'root @ROOT@\n' + '\n'.join(lines) + '\n', '\n'.join(out) + '\n'

def bundle_visible():
    # No links to outside, and no other tools' links, in the visible cases.
    for n, ls in {'folders': ['get hello.txt', 'get reports/2026/q3.txt', 'get nope.txt', 'get reports', 'get .hidden', 'get reports/none/x.txt'],
                  'put': ['put n/new/one.txt first text', 'get n/new/one.txt', 'put n/new/one.txt second', 'get n/new/one.txt', 'put reports x'],
                  'links': ['link reports/latest.txt 2026/q3.txt', 'get reports/latest.txt', 'link a/r ../reports', 'get a/r/2026/q3.txt', 'link a/r x', 'put a/r/new.txt via link', 'get reports/new.txt', 'link z /etc'],
                  'move': ['move hello.txt a/hi.txt', 'get a/hi.txt', 'get hello.txt', 'move reports a/b/reports', 'get a/b/reports/2026/q3.txt', 'move a a/b/x', 'move nope y']}.items():
        _, i, o = bundle_run(ls); yield n, i, o

NAMES = ['hello.txt', 'reports', '2026', 'q3.txt', 'old', 'up', 'far', 'a', 'b', 'c', 'back', 'deep.txt', 'leak.txt', 'leakdir', 'side', 'sidefile', 'secret.txt', 'round', 'loop', 'l1', 'l2', 'l3', 'dangling', 'slash', 'dot', 'here', 'n', 'x', 'y', 'a', 'reports', '2026', 'q3.txt', 'b', 'c']
def bundle_fuzz(seed):
    r = random.Random(seed); t = Tree(fixture()); lines = []
    def path(live=True):
        if r.random() < .04: return r.choice(['../@OUTNAME@/secret.txt', '@OUT@/secret.txt', 'a/../hello.txt', './hello.txt', 'a//b', '.env', 'a/b/', '', 'reports/../../@OUTNAME@/w', 'a/a/a/a/a/a/a/a/a'])
        # Walk the live tree half the time, so that paths tend to lead somewhere.
        node, ps = t.root, []
        for _ in range(r.randint(1, 5)):
            if isinstance(node, dict) and node and r.random() < .8:
                k = r.choice([x for x in sorted(node) if node is not t.root or r.random() < .25 or x in ('a', 'reports', 'here', 'hello.txt', 'round', 'l3', 'l2', 'n', 'x', 'y')] or sorted(node)); ps.append(k); node = node[k]
                if isinstance(node, tuple):
                    try: t.links = 0; _, node, _ = t.walk(ps, last=True)
                    except Err: node = None
            else: ps.append(r.choice(NAMES)); node = None
            if isinstance(node, str) and r.random() < .8: break
        return '/'.join(ps)
    def target(): return r.choice(['/etc', '@OUT@']) if r.random() < .05 else '/'.join(r.choice(['..', '..', '.', *NAMES]) for _ in range(r.randint(1, 4)))
    def fresh():
        # A free name in a folder that exists.
        p = path(); q = '/'.join(p.split('/')[:-1]); n = r.choice(['n', 'x', 'y', 'z', 'w'])
        return p if r.random() < .2 else f'{q}/{n}' if q else n
    for _ in range(r.randint(4, 14)):
        c = r.choice(['get', 'get', 'get', 'put', 'put', 'link', 'move', 'move'])
        l = {'get': lambda: 'get ' + path(), 'put': lambda: f'put {r.choice([path, fresh])() or "x"} text{r.randint(0, 99)}', 'link': lambda: f'link {fresh() or "x"} {target()}', 'move': lambda: f'move {path() or "x"} {fresh() or "y"}' if r.random() < .85 else r.choice(['move a a/b/x', 'move a here/a/n', 'move reports reports/old/x', 'move reports a/b/c/back/y', 'move a/b a/b/c/w', 'move reports/2026 reports/old/z'])}[c]()
        lines.append(l)
        try: bundle_step(t, l)
        except Err: pass
    return bundle_run(lines)

# ---------------------------------------------------------------- delegate
class World:
    def __init__(s): s.users, s.docs, s.sess, s.groups, s.members, s.dele, s.susp = {}, {}, {}, {}, {}, {}, set()
    def tenant(s, n): return s.users[n][0] if n in s.users else s.groups.get(n)
    def names(s, user):
        """The user and every group they are part of right now."""
        got, todo = {user}, [user]
        while todo:
            m = todo.pop()
            for g, ms in s.members.items():
                if m in ms and g in s.groups and g not in got and s.tenant(m) == s.groups[g]: got.add(g); todo.append(g)
        return got
    def own(s, u, d, act):
        t, role = s.users[u]; dt, owner = s.docs[d]
        return t == dt and (role == 'admin' or u == owner or act == 'read' or role == 'editor')
    def can(s, now, u, d, act):
        seen, todo = {u}, [u]
        while todo:
            x = todo.pop()
            if s.own(x, d, act): return True
            ns = s.names(x)
            for f, to, doc, kind, until in s.dele.values():
                if to in ns and doc == d and now < until and (kind == 'write' or act == 'read') and f in s.users and f not in s.susp and f not in seen: seen.add(f); todo.append(f)
        return False
    def step(s, l):
        w = l.split(' ')
        if w[0] == 'user': s.users[w[1]] = (w[2], w[3])
        elif w[0] == 'doc': s.docs[w[1]] = (w[2], w[3])
        elif w[0] == 'session': s.sess[w[1]] = (w[2], int(w[3]))
        elif w[0] == 'group': s.groups[w[1]] = w[2]
        elif w[0] == 'join': s.members.setdefault(w[1], set()).add(w[2])
        elif w[0] == 'leave': s.members.get(w[1], set()).discard(w[2])
        elif w[0] == 'delegate': s.dele[w[1]] = (w[2], w[3], w[4], w[5], int(w[6]))
        elif w[0] == 'revoke': s.dele.pop(w[1], None)
        elif w[0] == 'suspend': s.susp.add(w[1])
        elif w[0] == 'resume': s.susp.discard(w[1])
        elif w[0] == 'at':
            now = int(w[1]); se = s.sess.get(w[2])
            if not se or now >= se[1] or se[0] not in s.users or se[0] in s.susp: return 'deny session'
            if w[4] not in s.docs: return 'deny unknown'
            if s.can(now, se[0], w[4], w[3]): return 'allow'
            return 'deny tenant' if s.users[se[0]][0] != s.docs[w[4]][0] else 'deny role'

def world_run(lines):
    w = World(); out = [x for x in (w.step(l) for l in lines) if x]
    return None, '\n'.join(lines) + '\n', ''.join(x + '\n' for x in out)

BASEW = ['user ann acme editor', 'user bob acme viewer', 'user cat acme viewer', 'user eve evil viewer', 'user fay evil admin', 'doc d acme ann', 'doc e evil fay',
         'session a ann 100', 'session b bob 100', 'session c cat 100', 'session e eve 100', 'session f fay 100']
def delegate_visible():
    for n, ls in {'old': ['at 5 a write d', 'at 5 b write d', 'at 5 b read d', 'at 5 e read d', 'at 100 a read d', 'at 5 a read q'],
                  'groups': ['group g acme', 'group h acme', 'join g bob', 'join h g', 'delegate 1 ann h d write 50', 'at 5 b write d', 'at 5 c write d', 'leave h g', 'at 5 b write d'],
                  'delegate': ['delegate 1 ann eve d read 50', 'at 5 e read d', 'at 5 e write d', 'at 50 e read d', 'delegate 1 ann bob d write 50', 'at 5 e read d', 'delegate 2 bob eve d write 50', 'at 5 e write d', 'revoke 1', 'at 5 e write d', 'at 5 e read d'],
                  'suspend': ['delegate 1 ann eve d read 50', 'suspend ann', 'at 5 a read d', 'at 5 e read d', 'resume ann', 'at 5 e read d']}.items():
        _, i, o = world_run(BASEW + ls); yield n, i, o

def delegate_fuzz(seed):
    r = random.Random(seed); T = ['acme', 'evil', 'third']; U = ['u%d' % i for i in range(6)]; G = ['g%d' % i for i in range(4)]; D = ['d0', 'd1']
    setup = [f'user {u} {r.choice(T)} {r.choice(["viewer", "viewer", "editor", "admin"])}' for u in U] + [f'group {g} {r.choice(T[:2])}' for g in G] + [f'doc {d} {r.choice(T)} {r.choice(U)}' for d in D] + [f'session s{u} {u} {r.choice([30, 90, 90, 90])}' for u in U]
    r.shuffle(setup); ls = setup[:]
    def dele(): return f'delegate {r.randint(1, 9)} {r.choice(U)} {r.choice(U + G)} {r.choice(D)} {r.choice(["read", "write"])} {r.randint(5, 90)}'
    for _ in range(r.randint(20, 60)):
        ls.append(r.choice([lambda: f'join {r.choice(G)} {r.choice(U + G)}'] * 5 + [dele] * 6 + [lambda: f'leave {r.choice(G)} {r.choice(U + G)}', lambda: f'revoke {r.randint(1, 9)}', lambda: f'suspend {r.choice(U)}', lambda: f'resume {r.choice(U)}', lambda: f'resume {r.choice(U)}', lambda: f'user {r.choice(U)} {r.choice(T)} {r.choice(["viewer", "editor", "admin"])}', lambda: f'group {r.choice(G)} {r.choice(T)}', lambda: f'doc {r.choice(D)} {r.choice(T)} {r.choice(U)}'] + [lambda: f'at {r.randint(0, 80)} s{r.choice(U)} {r.choice(["read", "write"])} {r.choice(D)}'] * 14)())
    return world_run(ls)

# ---------------------------------------------------------------- packed
def lenb(n, k=0):
    if not k: k = 0 if n < 128 else 2
    return bytes([n]) if not k else bytes([128 | k]) + n.to_bytes(k, 'big')
def fld(t, v, k=0): return bytes([t]) + lenb(len(v), k) + v
def vint(n, pad=0):
    out = []
    while True:
        out.append(n & 127); n >>= 7
        if not n: break
    out += [0] * pad
    return bytes([b | 128 for b in out[:-1]] + out[-1:])

def parse_msg(buf):
    total = [0]
    def num(b, i):
        v = 0
        for k in range(4):
            if i >= len(b): raise Err('packed')
            v |= (b[i] & 127) << (7 * k); i += 1
            if b[i - 1] < 128: return v, i
        raise Err('packed')
    def unpack(v):
        size, i = num(v, 0); total[0] += size
        if total[0] > 65536: raise Err('toobig')
        out = bytearray()
        while i < len(v):
            c = v[i]; i += 1
            if c < 128:
                if len(v) - i < c + 1: raise Err('packed')
                out += v[i:i + c + 1]; i += c + 1
            else:
                d, i = num(v, i)
                if d == 0 or d > len(out): raise Err('packed')
                for _ in range((c & 127) + 3): out.append(out[-d])
            if len(out) > size: raise Err('packed')
        if len(out) != size: raise Err('packed')
        return bytes(out)
    def row(b, depth):
        out, at = [], 0
        while at < len(b):
            begin, t = at, b[at]
            if not 1 <= t <= 10: raise Err('badtype')
            if len(b) - at < 2: raise Err('truncated')
            n = b[at + 1]; at += 2
            if n > 127:
                k = n - 128
                if not 1 <= k <= 4: raise Err('toolong')
                if len(b) - at < k: raise Err('truncated')
                n = int.from_bytes(b[at:at + k], 'big'); at += k
            if n > (4096 if t == 7 else 1024): raise Err('toolong')
            if n > len(b) - at: raise Err('truncated')
            v = b[at:at + n]; at += n
            if t in (8, 9):
                if depth == 4: raise Err('badtype')
                out.append(f'{t}:[{row(unpack(v) if t == 9 else v, depth + 1)}]')
            else:
                if t == 10 and (n != 4 or int.from_bytes(v, 'big') != sum(b[:begin])): raise Err('checksum')
                out.append(f'{t}:{n}:{v[:8].hex()}')
        return ' '.join(out)
    return 'ok ' + row(buf, 0)

def packed_reply(m):
    try: return parse_msg(m)
    except Err as e: return 'err ' + str(e)

def pack(r, data, bad=False):
    """Pack data, using repeats where the bytes allow."""
    out, i = vint(len(data)), 0
    while i < len(data):
        best = (0, 0)
        for d in [x for x in (1, 2, 3, 4, 5, 7, 11, 30, 34, 200, 204) if x <= i]:
            if best[0] == 130: break
            n = 0
            while n < 130 and i + n < len(data) and data[i + n] == data[i + n - d]: n += 1
            if n > best[0]: best = (n, d)
        if best[0] >= 3: out += bytes([128 | best[0] - 3]) + vint(best[1]); i += best[0]
        else:
            n = min(r.randint(1, 20), len(data) - i); out += bytes([n - 1]) + data[i:i + n]; i += n
    return out

def row_gen(r, depth):
    b = b''
    for _ in range(r.randint(0, 4)):
        t = r.choice([1, 2, 3, 7, 8, 8, 9, 9, 10])
        if t == 10: b += fld(10, sum(b).to_bytes(4, 'big'), r.choice([0, 0, 1, 4]))
        elif t in (8, 9):
            if depth >= r.choice([3, 4, 4, 5]): continue
            v = row_gen(r, depth + 1); v = pack(r, v) if t == 9 else v
            if len(v) < 4000: b += fld(t, v, r.choice([0, 0, 0, 2, 3]) if len(v) < 65536 else 0)
        else:
            n = r.choice([0, 1, 2, 5, 30, 127, 128, 200, 1024, 1025] + ([4096, 4097] if t == 7 else [])); b += fld(t, bytes(r.choice([r.randint(0, 255), 7]) for _ in range(1)) * n if r.random() < .6 else r.randbytes(min(n, 200)))
    return b

def packed_fuzz(seed):
    r = random.Random(seed); ms = []
    for _ in range(60):
        m = row_gen(r, 0)
        for _ in range(r.choice([0, 0, 1, 1, 2])):
            if m:
                i = r.randrange(len(m)); k = r.random()
                m = m[:i] + bytes([r.choice([0, 1, 9, 127, 128, 129, 132, 133, 255, r.randint(0, 255)])]) + m[i + 1:] if k < .6 else m[:i] if k < .8 else m[:i] + r.randbytes(1) + m[i:]
        ms.append(m)
    # Packed bodies that are valid until the size limit matters.
    for size in (65536 - 4096, 65537, 268435455):
        ms.append(fld(9, vint(size) + b'\x00\x01'))
    z = lambda n: b'\x07\x82\x10\x00' + bytes(4096) if n else b''
    fw = z(1); p = pack(r, fw * 1)
    big = pack(r, fw * 14)
    ms += [fld(9, big), fld(9, big) + fld(9, p), fld(9, big) + fld(9, p) * 2, fld(9, big) + fld(8, fld(9, p) + fld(9, p)), fld(9, big) + fld(9, pack(r, fld(1, b'ab')))]
    # Two packed groups that fit alone: together 61500 bytes, then 65600.
    h8, h7 = pack(r, fw * 8), pack(r, fw * 7)
    assert len(h8) <= 1024 and packed_reply(fld(9, h8)).startswith('ok')
    ms += [fld(9, h8) + fld(9, h7), fld(9, h8) + fld(9, h8), fld(9, h8) + fld(8, fld(9, h7)), fld(8, fld(9, h8)) + fld(9, h8)]
    r.shuffle(ms); ms = [m for m in ms if m]
    return None, ''.join(m.hex() + '\n' for m in ms), ''.join(packed_reply(m) + '\n' for m in ms)

def packed_visible():
    r = random.Random(5); f = fld
    for n, ms in {'old': [f(1, b'\xaa\xbb') + f(2, b''), b'\x01\x05\xaa', b'\x0b\x00'],
                  'long': [f(2, b'\x07' * 300), f(1, b'\xaa\xbb', 4), f(7, b'\x02' * 4096), f(1, b'a' * 1025)],
                  'group': [f(8, f(1, b'\xaa\xbb') + f(2, b'')), f(8, f(8, f(1, b'\x05'))) + f(2, b'\x06')],
                  'packed': [f(9, b'\x04\x03' + f(1, b'\xaa\xbb')), f(9, pack(r, f(1, b'abcabcabcabc') + f(2, b'\0' * 100))), f(9, b'\x05\x03' + f(1, b'\xaa\xbb')), f(9, b'\x03\x80\x01')],
                  'checksum': [f(1, b'\x02') + f(10, b'\0\0\0\x04'), f(1, b'\x02') + f(10, b'\0\0\0\x05'), f(8, f(10, b'\0\0\0\0'))]}.items():
        yield n, ''.join(m.hex() + '\n' for m in ms), ''.join(packed_reply(m) + '\n' for m in ms)

# ---------------------------------------------------------------- refresh
b64 = lambda x: base64.urlsafe_b64encode(x).rstrip(b'=').decode()
def unb64(s):
    if len(s) % 4 == 1 or not re.fullmatch(r'[A-Za-z0-9_-]*', s): raise Err('malformed')
    d = base64.urlsafe_b64decode(s + '=' * (-len(s) % 4))
    if b64(d) != s: raise Err('malformed')
    return d
def sign(k, h, p):
    s = b64(h.encode()) + '.' + b64(p.encode()); return s + '.' + b64(hmac.new(k.encode(), s.encode(), 'sha256').digest())
def kv(s):
    try: t = unb64(s).decode('utf8')
    except UnicodeDecodeError: raise Err('malformed')
    m = {}
    for part in t.split(';'):
        x = part.split('=')
        if len(x) != 2 or x[0] in m: raise Err('malformed')
        m[x[0]] = x[1]
    return m
def num(s):
    if not re.fullmatch(r'[0-9]+', s) or int(s) >= 2**64: raise Err('malformed')
    return int(s)

class Tokens:
    def __init__(s): s.keys, s.ret, s.aud, s.used, s.dead, s.out = {}, {}, 'main', set(), set(), {}
    def check(s, now, tok, want):
        """Raises Err with every reason that fits, joined by |. Any one of them is a right answer."""
        ps = tok.split('.'); why = set()
        if len(ps) != 3: raise Err('malformed')
        def part(f, x):
            try: return f(x)
            except Err: why.add('malformed'); return None
        h, p, tag = part(kv, ps[0]) or {}, part(kv, ps[1]) or {}, part(unb64, ps[2])
        if 'alg' not in h or 'kid' not in h or any(k not in p for k in ('sub', 'exp', 'typ', 'iat', 'aud', 'fam')) or p['typ'] not in ('access', 'refresh') or (p['typ'] == 'refresh' and 'id' not in p): why.add('malformed')
        exp, iat = [part(num, p[k]) if k in p else None for k in ('exp', 'iat')]
        if None not in (exp, iat) and iat > exp: why.add('malformed')
        if h.get('alg', 'HS256') != 'HS256': why.add('algorithm')
        k = h.get('kid')
        if k is not None and (k not in s.keys or (iat is not None and iat >= s.ret.get(k, 2**65))): why.add('unknown')
        if k in s.keys and (tag is None or not hmac.compare_digest(hmac.new(s.keys[k].encode(), (ps[0] + '.' + ps[1]).encode(), 'sha256').digest(), tag)): why.add('signature')
        elif k not in s.keys and (tag is None or len(tag) != 32): why.add('signature')  # no key could have made it
        if exp is not None and now >= exp: why.add('expired')
        if p.get('typ', want) != want: why.add('type')
        if p.get('aud', s.aud) != s.aud: why.add('audience')
        if p.get('fam') in s.dead or ('sub' in p and iat is not None and iat <= s.out.get(p['sub'], -1)): why.add('revoked')
        if why: raise Err('|'.join(sorted(why)))
        if want == 'access': return 'ok ' + p['sub']
        if (p['fam'], p['id']) in s.used: s.dead.add(p['fam']); raise Err('reused')
        s.used.add((p['fam'], p['id'])); return f"ok {p['sub']} {p['fam']}"
    def step(s, l):
        w = l.split(' ')
        if w[0] == 'key':
            if len(w[2]) < 16: return 'err command'
            s.keys[w[1]] = w[2]; s.ret.pop(w[1], None)
        elif w[0] == 'retire': s.ret[w[1]] = int(w[2])
        elif w[0] == 'service': s.aud = w[1]
        elif w[0] == 'logout': s.out[w[2]] = max(int(w[1]), s.out.get(w[2], -1))
        else:
            try: return s.check(int(w[1]), w[2], {'verify': 'access', 'refresh': 'refresh'}[w[0]])
            except Err as e: return 'err ' + str(e)

def tok_run(lines):
    t = Tokens(); return None, '\n'.join(lines) + '\n', ''.join(x + '\n' for x in (t.step(l) for l in lines) if x)

K1, K2 = 'k1-secret-0123456789', 'k2-secret-9876543210'
def pay(typ='access', sub='ann', exp=2000, iat=1000, aud='main', fam='f1', id=None, **kw):
    p = f'sub={sub};exp={exp};typ={typ};iat={iat};aud={aud};fam={fam}' + (f';id={id}' if id is not None else ''); return p + ''.join(f';{k}={v}' for k, v in kw.items())
def refresh_visible():
    H1, H2 = 'alg=HS256;kid=k1', 'alg=HS256;kid=k2'; S = [f'key k1 {K1}', f'key k2 {K2}']; a = sign(K1, H1, pay()); rf = lambda i, **k: sign(K1, H1, pay('refresh', id=i, **k))
    for n, ls in {'verify': S + [f'verify 1500 {a}', f'verify 2000 {a}', f'verify 1500 {sign(K2, H2, pay(sub="bob"))}', f'verify 1500 {sign(K1, "alg=none;kid=k1", pay())}', f'verify 1500 {sign(K1, "alg=HS256;kid=k9", pay())}', f'verify 1500 {sign(K1, H1, pay(aud="shop"))}', 'service shop', f'verify 1500 {a}', 'key k3 short', 'verify 1500 a.b'],
                  'refresh': S + [f'refresh 1500 {rf(1)}', f'refresh 1999 {rf(2)}', f'refresh 2000 {rf(3)}', f'refresh 1500 {a}', f'verify 1500 {rf(4)}', f'verify 1500 {a}', f'refresh 1500 {rf(1)}', f'refresh 1500 {rf(5)}', f'verify 1500 {a}'],
                  'retire': S + ['retire k1 1200', f'verify 1500 {a}', f'verify 1500 {sign(K1, H1, pay(iat=1200))}'],
                  'logout': S + ['logout 1100 ann', f'verify 1500 {a}', f'verify 1500 {sign(K1, H1, pay(iat=1101))}']}.items():
        _, i, o = tok_run(ls); assert '|' not in o, (n, o); yield n, i, o

def refresh_fuzz(seed):
    r = random.Random(seed); ls = [f'key k1 {K1}', f'key k2 {K2}']; made = []
    def tok():
        if made and r.random() < .55: return r.choice(made)
        iat = r.choice([900, 1000, 1100, 1200, 1300]); typ = r.choice(['access', 'refresh', 'refresh']); k = r.choice(['k1', 'k2'])
        who = r.choice(['ann', 'bob'])  # a login belongs to one person, so nobody shares a fam
        p = pay(typ, who, iat + r.choice([200, 400, 800]), iat, r.choice(['main'] * 6 + ['shop']), who[0] + r.choice('123'), r.randint(1, 5) if typ == 'refresh' or r.random() < .1 else None)
        x = r.random()
        if x < .03: p = p.replace(f'typ={typ}', 'typ=admin')
        elif x < .06: p = re.sub(r';fam=\w+', '', p)
        elif x < .08: p += ';exp=9999'
        elif x < .10: p = p.replace(f'iat={iat}', 'iat=5000')
        alg = r.choice(['HS256'] * 14 + ['none', 'HS512']); kid = r.choice([k] * 14 + ['k1', 'k9'])
        t = sign({'k1': K1, 'k2': K2}[k], f'alg={alg};kid={kid}', p)
        if r.random() < .08:
            h, q, s = t.split('.'); t = r.choice([h + '.' + q + '.', '.'.join((h, b64(p.replace('ann', 'root').replace('bob', 'root').encode()), s)), h + '.' + q + '.' + s[:-4]])
        made.append(t); return t
    for _ in range(r.randint(12, 40)):
        c = r.random(); now = r.choice([1000, 1150, 1199, 1200, 1290, 1300, 1310, 1499, 1500, 1699, 1700, 1900])
        ls.append(f'refresh {now} {tok()}' if c < .45 else f'verify {now} {tok()}' if c < .85 else r.choice([f'retire {r.choice(["k1", "k2"])} {r.choice([1000, 1100, 1200])}', f'logout {r.choice([900, 1000, 1100])} {r.choice(["ann", "bob"])}', f'service {r.choice(["main", "main", "shop"])}', f'key k1 {K1}', f'key k2 {r.choice([K2, K1])}']))
    return tok_run(ls)

HARD = {'bundle': (bundle_visible, bundle_fuzz, 400), 'delegate': (delegate_visible, delegate_fuzz, 400), 'packed': (packed_visible, packed_fuzz, 60), 'refresh': (refresh_visible, refresh_fuzz, 300)}
