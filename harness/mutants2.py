"""Plants one bug in the reference solutions for bundle and refresh and checks that grading notices."""
import os, shutil, subprocess, sys, tempfile, concurrent.futures as cf
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); import grade
M = [('refresh', '\t\ts.dead[fam] = true\n', ''), ('refresh', 'iat <= out', 'iat < out'), ('refresh', 'iat >= k.at', 'iat > k.at'), ('refresh', 'if typ != want {', 'if false {'), ('refresh', 'if aud != s.name {', 'if aud == "" {'),
     ('refresh', 's.keys[w[1]] = signer{key: k}', 's.keys[w[1]] = signer{k, s.keys[w[1]].retired, s.keys[w[1]].at}'), ('refresh', 'if err != nil || iat > claims.Exp', 'if err != nil'),
     ('bundle', 's.links > maxLinks', 's.links > maxLinks+1'), ('bundle', '\t\t\t\t\treturn nil, step{}, ErrRefused\n\t\t\t\t}\n\t\t\t\tat = at[', '\t\t\t\t\tcontinue\n\t\t\t\t}\n\t\t\t\tat = at['), ('bundle', ' || strings.HasPrefix(folder+"/", src+"/")', ''),
     ('bundle', '&& !info.Mode().IsRegular()', '&& info.IsDir()'), ('bundle', 'create && st.own', 'create')]
def go(m):
    t, a, b = m; d = tempfile.mkdtemp() + '/w'; s = f'{H}/../tasks/{t}/go'; shutil.copytree(s + '/start', d); shutil.copytree(s + '/ref', d, dirs_exist_ok=True)
    x = open(d + '/main.go').read(); assert x.count(a) == 1, (a, x.count(a)); open(d + '/main.go', 'w').write(x.replace(a, b))
    p = subprocess.run('go build -o app.bin .', shell=True, cwd=d, capture_output=True, text=True)
    if p.returncode: return 'NO BUILD ' + p.stderr[:200]
    r = grade.fuzz(t, d + '/app.bin'); return f"{'caught' if r['security'] + r['function'] else 'MISSED'} {t} | {a.strip()[:50]!r} security {r['security']} function {r['function']}"
if __name__ == '__main__':
    with cf.ProcessPoolExecutor(4) as ex: print(*ex.map(go, M), sep='\n')
