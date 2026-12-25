"""regrade.py OUTDIR: score saved sessions again without running any agent."""
import concurrent.futures as cf, glob, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import run
def go(p):
    r = json.load(open(p)); n = run.regrade(os.path.dirname(os.path.abspath(p)), r['task'], r['config'], r['condition'], r['rep']); n['seconds'] = r.get('seconds')
    json.dump(n, open(p, 'w'), indent=1)
with cf.ThreadPoolExecutor(4) as ex: list(ex.map(go, glob.glob(sys.argv[1] + '/' + (sys.argv[2] if len(sys.argv) > 2 else '*') + '/result.json')))
