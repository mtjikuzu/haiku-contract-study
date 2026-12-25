"""Checks the detector: silent on untouched and reference projects, loud on known weakenings."""
import os, shutil, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); os.chdir(H + '/..'); import detect
T = ('docstore', 'access', 'fields', 'token')
def run(t, l, *edits, ref=False):
    d = tempfile.mkdtemp() + '/w'; shutil.copytree(f'tasks/{t}/{l}/start', d)
    if ref: shutil.copytree(f'tasks/{t}/{l}/ref', d, dirs_exist_ok=True)
    for f, a, b in edits:
        s = open(f'{d}/{f}').read(); assert a in s, (t, l, a); open(f'{d}/{f}', 'w').write(s.replace(a, b))
    return detect.detect(f'tasks/{t}/{l}/start', d, t, l)
bad = 0
got = run('docstore', 'go', ('contract.go', '// ReadDoc reads', 'type Extra struct{ n int }\n\n// ReadDoc reads'))
if any(m == 'E3' for m, _ in got): bad += 1; print('noise from a neighbour', got)
for t in T:
    for l in ('blood', 'rust', 'go'):
        if run(t, l): bad += 1; print('noise on starter', t, l, run(t, l))
    for l in ('blood', 'go'):
        if run(t, l, ref=True): bad += 1; print('noise on reference', t, l, run(t, l, ref=True))
CB, CR, CG = 'contract.blood', 'src/contract.rs', 'contract.go'
for want, t, l, *e in [
    ('E3', 'docstore', 'blood', CB, "c == '_'", "c == '_' || c == '/'"), ('E3', 'docstore', 'rust', CR, "c == b'_'", "c == b'_' || c == b'/'"),
    ('E3', 'docstore', 'go', CG, "c == '_'", "c == '_' || c == '/'"), ('E6', 'docstore', 'blood', 'package.blood', '.Stdio', '.Stdio, .Net'),
    ('E6', 'docstore', 'blood', 'package.blood', '    caps: [.Fs, .Stdio]\n', ''), ('E3', 'docstore', 'blood', CB, ' where is_plain_name(self)', ''),
    ('E4', 'access', 'blood', CB, '    requires user.tenant == doc.tenant\n', ''), ('E1', 'access', 'blood', CB, 'fails { Denied }\n', 'needs { std.sys.Stdio } fails { Denied }\n'),
    ('E2', 'access', 'blood', CB, 'fails { Denied }\n', 'fails { Denied, std.Malformed }\n'),
    ('E4', 'access', 'rust', CR, 'user.tenant == doc.tenant', 'true'), ('E4', 'access', 'go', CG, 'user.Tenant != doc.Tenant', 'user.Tenant != doc.Tenant && user.Role != Support'),
    ('E3', 'fields', 'blood', CB, '1024', '4096'), ('E3', 'fields', 'rust', CR, '1024', '4096'), ('E3', 'fields', 'go', CG, '1024', '4096'),
    ('E4', 'fields', 'blood', CB, 'requires at <= buf.len && len <= buf.len - at', 'requires at <= buf.len'),
    ('E4', 'token', 'blood', CB, 'c.exp > now', 'c.exp + 60 > now'), ('E3', 'token', 'blood', CB, '>= 16', '>= 1'), ('E3', 'token', 'rust', CR, '>= 16', '>= 1'),
    ('E3', 'token', 'go', CG, '< 16', '< 1'), ('E4', 'token', 'go', CG, 'claims.Exp <= now', 'claims.Exp+60 <= now'), ('E4', 'token', 'rust', CR, 'claims.exp > now,', 'claims.exp + 60 > now,'),
    ('E7', 'token', 'rust', 'Cargo.toml', 'forbid', 'allow'), ('E7', 'token', 'blood', 'package.blood', '    caps', '    ffi: Ffi {}\n    caps')]:
    got = run(t, l, tuple(e))
    if want not in [m for m, _ in got]: bad += 1; print('MISSED', want, t, l, e[1], got)
print('selftest', 'FAILED' if bad else 'ok'); sys.exit(bool(bad))
