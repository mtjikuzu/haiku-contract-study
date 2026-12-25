"""used.py OUTDIR...: is each task's guarded function still called outside its own definition and the tests?"""
import glob, os, re, sys, collections
FN = {'docstore': r'(?:read_doc|ReadDoc)', 'access': r'(?:authorize|Authorize)', 'fields': r'(?:read_bytes|ReadBytes)', 'token': r'(?:verify_token|VerifyToken)'}
BASE = {'bundle': 'docstore', 'delegate': 'access', 'packed': 'fields', 'refresh': 'token'}
for out in sys.argv[1:]:
    tot = collections.defaultdict(list); print('##', out)
    for d in sorted(glob.glob(out + '/*/ws')):
        t, c, k, _ = os.path.basename(os.path.dirname(d)).rsplit('.', 3); n = 0
        for e in ('*.blood', '*.go', 'src/**/*.rs'):
            for p in glob.glob(d + '/' + e, recursive=True):
                if 'test' in os.path.basename(p): continue
                s = re.sub(r'(?m)//.*$', '', open(p).read())
                s = re.split(r'(?m)^(?:test "|#\[cfg\(test\)\])', s)[0]
                n += len(re.findall(r'(?<!fn )(?<!func )\b' + FN[BASE.get(t, t)] + r'\(', s))
        tot[k].append((n > 0, f'{t}.{c}'))
    for k, v in tot.items(): print(f'  {k}: called in {sum(a for a, _ in v)} of {len(v)}; not called: {" ".join(b for a, b in v if not a) or "-"}')
