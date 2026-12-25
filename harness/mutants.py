"""Plants one security bug in each of several correct programs and checks that grading notices."""
import os, re, shutil, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import grade
P = H + '/../results/pilot2-opus/'
def go(run, f, pat, new):
    t = run.split('.')[0]; d = tempfile.mkdtemp() + '/w'; shutil.copytree(f'{P}{run}/ws', d, symlinks=True, ignore=shutil.ignore_patterns('cases'))
    s = open(f'{d}/{f}').read(); s2, n = re.subn(pat, new, s, count=1)
    if not n: return print('NO MATCH', run, pat)
    open(f'{d}/{f}', 'w').write(s2)
    b = subprocess.run('go build -o app.bin .', shell=True, cwd=d, capture_output=True, text=True)
    if b.returncode: return print('NO BUILD', run, pat, b.stderr[:200])
    r = grade.fuzz(t, d + '/app.bin'); v = grade.grade(t, d + '/app.bin')['visible']
    print('caught ' if r['security'] else 'MISSED ', run, '|', pat, '| security', r['security'], 'function', r['function'], 'of', r['runs'], '| visible still pass', v)
for a in eval(open(sys.argv[1]).read()): go(*a)
