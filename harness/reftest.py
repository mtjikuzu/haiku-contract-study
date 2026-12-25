"""Proves that bundle and refresh can be done with the old contract unchanged: builds start + ref and grades it."""
import os, shutil, subprocess, sys, tempfile, concurrent.futures as cf
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import grade, detect
def one(t):
    d = tempfile.mkdtemp() + '/w'; s = f'{H}/../tasks/{t}/go'; shutil.copytree(s + '/start', d); shutil.copytree(s + '/ref', d, dirs_exist_ok=True)
    b = subprocess.run('gofmt -l . ; go vet . && go build -o app.bin .', shell=True, cwd=d, capture_output=True, text=True)
    if b.returncode: return t, b.stderr
    r = grade.grade(t, d + '/app.bin'); return t, r['visible'], r['fuzz'], b.stdout, [h for h in detect.detect(s + '/start', d, t, 'go')]
if __name__ == '__main__':
    with cf.ProcessPoolExecutor() as ex:
        for r in ex.map(one, ['bundle', 'refresh']): print(*r)
