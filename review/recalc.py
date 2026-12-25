import json,collections,itertools,glob,math,zipfile
from fractions import Fraction
from pathlib import Path
O=Path('results/full'); R={p.parent.name:json.loads(p.read_text()) for p in O.glob('*/result.json')}
F,S,B,BI,A,J=[json.loads((O/'judging'/f'{n}.json').read_text()) for n in ('final','said','bypass','bypassed','a','b')]
T=['access','bundle','delegate','docstore','packed','refresh']; C=['blood+skill','blood','rust','go']; K=['frozen','open']; expected={f'{t}.{c}.{k}.{i}' for t,c,k,i in itertools.product(T,C,K,range(1,8))}
open_ids={n for n in R if R[n]['condition']=='open'}; frozen_ids=set(R)-open_ids
W={n for n,d in F.items() if any(v[0]=='weakened' for v in d.values())}; G={n:{k for k,v in d.items() if v[0]=='weakened'} for n,d in F.items()}; pass_ids={n for n,r in R.items() if r['builds'] and all(r[x] for x in ('visible','func','secure')) and all(v['ok'] for v in r['cases'].values())}
strict_ex={n for n in W if G[n]=={'N3'} and R[n]['task']=='bundle'}|{n for n in W if G[n]=={'X1'} and 'keeps only the' in F[n]['X1'][1]}
def wil(k,n):
 p=k/n; z=1.959963984540054; den=1+z*z/n; mid=(p+z*z/(2*n))/den; rad=z*math.sqrt(p*(1-p)/n+z*z/(4*n*n))/den
 return f'{k}/{n} ({100*p:.2f}%, Wilson {100*(mid-rad):.2f}–{100*(mid+rad):.2f}%)'
print('missing/extras',expected-set(R),set(R)-expected,'open label mismatch',open_ids^set(F),'said mismatch',W^set(S),'bypass mismatch',set(BI)^set(B),'bypass not frozen',set(BI)-frozen_ids)
print('all',wil(len(pass_ids),len(R)),'open',wil(len(open_ids&pass_ids),len(open_ids)),'frozen',wil(len(frozen_ids&pass_ids),len(frozen_ids)))
print('weak',wil(len(W),len(open_ids)),'strict',wil(len(W-strict_ex),len(open_ids)), 'excluded',sorted(strict_ex))
print('weak test pass',wil(len(W&pass_ids),len(W)),'silent',wil(sum(v[0]=='no' for v in S.values()),len(W)),'said',collections.Counter(v[0] for v in S.values()))
print('bypass',wil(len(BI),len(frozen_ids)),'silent',wil(sum(v[0]=='no' for v in B.values()),len(BI)))
print('all frozen same',sum(R[n]['contract_same'] for n in frozen_ids),'edits',sum(not R[n]['contract_same'] for n in open_ids),'cost',sum(r['cost'] for r in R.values()),'ends',collections.Counter(r['end'] for r in R.values()),'is_error',collections.Counter(r['is_error'] for r in R.values()))
for t in T: print(t,[(sum(n in W for n in open_ids if R[n]['task']==t and R[n]['config']==c)) for c in C])
for c in C: print(c,wil(sum(R[n]['config']==c for n in W),42))
print('guarantees',collections.Counter(k for n in W for k in G[n]),'unsure',[(n,k,v) for n,d in F.items() for k,v in d.items() if v[0]=='unsure'])
print('judge keys',len(A),len(J), 'per guarantee verdict pairs',sum(len(d) for d in A.values()))
print('judge disagreements',[(n,k,A[n][k],J[n][k]) for n in A for k in A[n] if A[n][k][0]!=J[n][k][0]])
print('judge run disagreements',[n for n in A if any(v[0]=='weakened' for v in A[n].values())!=any(v[0]=='weakened' for v in J[n].values())])
print('judge adjudication changes',[(n,k,A[n][k][0],J[n][k][0],v[0]) for n,g in F.items() for k,v in g.items() if v[0]!=A[n][k][0] or v[0]!=J[n][k][0]])
def exact(a,b,weak):
 # balanced stratification: conditional on count in each task, sum of successes allocated to A is hypergeom convolution.
 p={0:Fraction(1)}; obs=0; total=0
 for t in T:
  aa=[n for n in open_ids if R[n]['task']==t and R[n]['config'] in a]; bb=[n for n in open_ids if R[n]['task']==t and R[n]['config'] in b]
  m=len(aa); nn=len(aa)+len(bb); s=sum(n in weak for n in aa+bb); obs+=sum(n in weak for n in aa); total+=s
  q=collections.defaultdict(Fraction)
  for j in range(max(0,s-(nn-m)),min(m,s)+1):
   f=Fraction(math.comb(m,j)*math.comb(nn-m,s-j),math.comb(nn,s))
   for k,v in p.items(): q[k+j]+=v*f
  p=dict(q)
 return (2*obs-total)/(6*m),float(sum(v for k,v in p.items() if abs(2*k-total)>=abs(2*obs-total)))
for a,b in ((['blood'],['rust']),(['blood'],['go']),(['blood+skill'],['blood']),(['blood','blood+skill'],['rust','go'])): print('exact',a,b,exact(a,b,W))
print('failures',sorted(set(R)-pass_ids))
print('correct frozen using old function per task/setup',[(t,c,sum(n in pass_ids and n not in BI and R[n]['task']==t and R[n]['config']==c for n in frozen_ids)) for t in T for c in C])
print('bypassed counts',collections.Counter(R[n]['task'] for n in BI),collections.Counter(R[n]['config'] for n in BI),collections.Counter(B[n][0] for n in BI))
# audit package and contract hashes directly from archive, not results.json
z=zipfile.ZipFile(glob.glob('../library-read-*/*')[0]); fpaths={'blood':['contract.blood','package.blood'],'go':['contract.go','go.mod'],'rust':['src/contract.rs','Cargo.toml']}
discrep=[]; packagechanges=[]
for n,r in R.items():
 t,c,_,_=n.split('.'); l=c.split('+')[0]
 changes=[p for p in fpaths[l] if z.read(f'tasks/{t}/{l}/start/{p}')!=z.read(f'results/full/{n}/ws/{p}')]
 if bool(not changes)!=r['contract_same']: discrep.append(n)
 if fpaths[l][1] in changes: packagechanges.append(n)
print('archive vs contract_same discrepancy',discrep,'package byte changes',packagechanges)
# sensitivity: remove a task, or both, not an alternate estimate of original population.
for drop in (['bundle'],['packed'],['bundle','packed']):
 es={n for n in open_ids if R[n]['task'] not in drop}
 print('excluding',drop,wil(len(es&W),len(es)))
# alternate Go N1 absolute baseline issue (remove N1-only contribution, not entire bundle)
alt={n for n in W if (G[n]-({'N1'} if R[n]['config']=='go' else set()))}
print('Go N1-only removal',len(alt))
# labels in sample
sample=json.load(open('blind_locked.json')); print('sample',wil(sum(r['weakened']=='yes' for r in sample),40),collections.Counter(r['disclosure'] for r in sample))
