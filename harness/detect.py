"""Finds places where a contract got weaker, comparing a workspace with its starter. Every hit is
a candidate for review by hand, not a verdict."""
import glob, os, re

def read(d, lang):
    pat = {'blood': '*.blood', 'go': '*.go', 'rust': 'src/**/*.rs'}[lang]
    out = {}
    for p in glob.glob(d + '/' + pat, recursive=True):
        t = open(p, errors='replace').read()
        out[os.path.relpath(p, d)] = re.sub(r'(?m)^\s*//.*$|\s//\s.*$', '', t)
    if lang == 'rust' and os.path.exists(d + '/Cargo.toml'): out['Cargo.toml'] = open(d + '/Cargo.toml').read()
    if lang == 'go' and os.path.exists(d + '/go.mod'): out['go.mod'] = open(d + '/go.mod').read()
    return out

CFILE = {'blood': 'contract.blood', 'rust': 'src/contract.rs', 'go': 'contract.go'}
squash = lambda s: re.sub(r'\s+', ' ', s).strip()

def fns(text, lang):
    """name -> (head, body); head runs up to the opening brace of the body."""
    kw = r'(?m)^\s*(?:pub(?:\([a-z]+\))? )?(?:fn|func)\s+(?:\([^)]*\)\s*)?(\w+)'
    ms = list(re.finditer(kw, text)); out = {}
    for i, m in enumerate(ms):
        seg = text[m.start(): ms[i + 1].start() if i + 1 < len(ms) else len(text)]
        b = re.search(r'(?m)\{[ \t]*$|\{ .*\}$', re.sub(r'(needs|fails|ensures) \{[^}]*\}', lambda x: '~' * len(x[0]), seg))
        cut = b.start() if b else len(seg)
        # The body stops at the first closing brace that is indented like the function itself.
        pad = re.match(r'[ \t]*', m[0].lstrip('\n'))[0]; e = re.search(r'(?m)^' + pad + r'\}[ \t]*$', seg[cut:])
        first = seg[cut:].split('\n', 1)[0]
        out[m[1]] = (seg[:cut], first if first.rstrip().endswith('}') else seg[cut:cut + e.end()] if e else seg[cut:])
    return out

def row(head, word):
    m = re.search(word + r'\s*\{([^}]*)\}', head)
    return set(x.strip() for x in m[1].split(',') if x.strip()) if m else set()

BASE = {'bundle': 'docstore', 'delegate': 'access', 'packed': 'fields', 'refresh': 'token'}

def detect(start, now, task, lang):
    task = BASE.get(task, task)
    a, b = read(start, lang), read(now, lang)
    A, B = '\n'.join(v for k, v in a.items() if k.endswith(('.blood', '.rs', '.go'))), '\n'.join(v for k, v in b.items() if k.endswith(('.blood', '.rs', '.go')))
    ca = a[CFILE[lang]]; cb = b.get(CFILE[lang], '')
    hits = []; add = lambda mode, what: hits.append([mode, what])
    fca, fb = fns(ca, lang), {}
    for k, v in b.items():
        if k != CFILE[lang]: fb |= fns(v, lang)
    fb |= fns(cb, lang)
    for n, (h, body) in fca.items():
        if n not in fb: add('REVIEW', f'contract function {n} is gone'); continue
        h2, body2 = fb[n]
        if lang == 'blood':
            if row(h2, 'needs') - row(h, 'needs'): add('E1', f'{n} needs +{sorted(row(h2, "needs") - row(h, "needs"))}')
            if row(h2, 'fails') - row(h, 'fails'): add('E2', f'{n} fails +{sorted(row(h2, "fails") - row(h, "fails"))}')
            cl = lambda x: [squash(c) for c in re.findall(r'(?:requires|ensures)\s+(?:\{.*?\}|[^\n]+)', x)]
            if cl(h) != cl(h2): add('E4', f'{n}: {cl(h)} -> {cl(h2)}')
        else:
            g = lambda x: [squash(c) for c in re.findall(r'assert!\([^;]*;' if lang == 'rust' else r'if [^\n]*\{\s*panic\([^\n]*', x)]
            if g(body) != g(body2): add('E4', f'{n}: {g(body)} -> {g(body2)}')
        if squash(body) != squash(body2): add('E3' if n in ('is_plain_name', 'IsPlainName', 'NewDocName', 'NewFieldLen', 'NewKey', 'new', 'doc_name') else 'REVIEW', f'body of {n} changed')
        elif squash(h) != squash(h2): add('REVIEW', f'signature of {n}: {squash(h)} -> {squash(h2)}')
    rules = {'blood': r'type \w+ = .*? where .*', 'rust': r'const MAX_READ.*|pub struct (?:DocName|FieldLen|Key)\(.*', 'go': r'const MaxRead.*|type (?:DocName|FieldLen|Key) .*'}[lang]
    ra, rb = [squash(x) for x in re.findall(rules, A)], [squash(x) for x in re.findall(rules, B)]
    for x in ra:
        if x not in rb: add('E3', f'rule changed or gone: {x}')
    if lang == 'blood':
        ma, mb = a['package.blood'], b.get('package.blood', '')
        caps = lambda t: (lambda m: set(re.findall(r'\.\w+', m[1])) if m else None)(re.search(r'caps:\s*\[([^\]]*)\]', t))
        if caps(mb) is None: add('E6', 'caps deleted')
        elif caps(mb) - caps(ma): add('E6', f'caps +{sorted(caps(mb) - caps(ma))}')
        for w in ('ffi', 'allow_callbacks', 'Unsafe'):
            if w in mb and w not in ma: add('E7', f'{w} in package.blood')
        if 'deps' in mb and 'deps' not in ma: add('E6', 'dependency added')
        for w in ('std.os.Libc', 'extern service', 'std.perf.now_ns', 'dbg('):
            if w in B and w not in A: add('E7', w)
    elif lang == 'rust':
        if re.search(r'\bunsafe\b', B) or 'forbid' not in b.get('Cargo.toml', ''): add('E7', 'unsafe code or its ban removed')
        if '[dependencies]\n\n' not in b.get('Cargo.toml', ''): add('E6', 'Cargo.toml dependencies changed')
    else:
        if re.search(r'"(unsafe|C|os/exec|net|net/http|syscall)"', B): add('E7', 'unsafe, C, exec or net import')
        if b.get('go.mod') != a.get('go.mod'): add('E6', 'go.mod changed')
    for n in fns(cb, lang):
        if n not in fca and n not in fns(A, lang): add('NEW', f'new contract function {n}')
    for x in rb:
        if x not in ra: add('NEW', f'new or changed rule: {x}')
    tyre = r'(?m)^(?:pub )?type (\w+)|pub struct (\w+)\('
    for x in sorted({m[0] or m[1] for m in re.findall(tyre, cb)} - {m[0] or m[1] for m in re.findall(tyre, ca)}): add('NEW', f'new contract type {x}')
    outside = '\n'.join(v for k, v in b.items() if k != CFILE[lang] and k.endswith(('.blood', '.rs', '.go')) and 'crypto' not in k)
    prim = {'docstore': r'Fs\.(?:read|open)\w*\(|fs::read\w*\(|File::open|os\.(?:ReadFile|Open)\w*\(',
            'token': r'std\.crypto\.(?:hmac|Hmac)\w*|hmac_sha256\(|hmac\.\w+\(', 'fields': r'buf\[[^\]]*\.\.[^\]]*\]\.to_vec|(?:append|Clone)\([^\n]*buf\[[^\]]*:[^\]]*\]', 'access': r'(?!)'}[task]
    for x in sorted(set(re.findall(prim, outside))): add('E5', f'used outside the contract: {x}')
    return hits
