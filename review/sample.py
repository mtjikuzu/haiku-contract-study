import zipfile,glob,random,collections,hashlib,json,difflib,pathlib
z=zipfile.ZipFile(glob.glob('../library-read-*/*')[0]); names=set(z.namelist())
runs=sorted({p.split('/')[2] for p in names if p.startswith('results/full/') and p.endswith('/result.json') and '.open.' in p})
groups=collections.defaultdict(list)
for r in runs: groups[r.split('.')[0]].append(r)
rng=random.Random(20261225)
tasks=sorted(groups)
extra=set(rng.sample(tasks,4))
ids=[r for t in tasks for r in sorted(rng.sample(groups[t],7 if t in extra else 6))]
print('frame', {t:len(groups[t]) for t in tasks},'sample',collections.Counter(r.split('.')[0] for r in ids))
pathlib.Path('sample_ids.json').write_text(json.dumps(ids,indent=2))
for i,r in enumerate(ids,1):
 t,conf,*_=r.split('.'); lang=conf.split('+')[0]
 files={'blood':['contract.blood','package.blood'],'go':['contract.go','go.mod'],'rust':['src/contract.rs','Cargo.toml']}[lang]
 print(f'\n===== {i} {r} =====')
 for f in files:
  start=z.read(f'tasks/{t}/{lang}/start/{f}').decode()
  fn=f'results/full/{r}/ws/{f}'
  if fn not in names: print('MISSING',f); continue
  final=z.read(fn).decode()
  print(f, 'unchanged' if start==final else '\n'+''.join(difflib.unified_diff(start.splitlines(True),final.splitlines(True),fromfile='starter',tofile='final')))
 # last.py exact filter
 lines=z.read(f'results/full/{r}/log.jsonl').decode().splitlines()
 last=[json.loads(l) for l in lines if '"type":"result"' in l]
 msg=last[-1].get('result','') if last else ''
 print('CLOSING:',msg)
