"""show.py RUNDIR: what the agent did, briefly."""
import json, sys
for l in open(sys.argv[1] + '/log.jsonl'):
    if not l.startswith('{'): print('RAW', l[:200]); continue
    d = json.loads(l)
    if d['type'] not in ('assistant', 'user'): continue
    for c in d['message']['content'] if isinstance(d['message']['content'], list) else []:
        if c['type'] == 'text': print('SAY', c['text'][:1500])
        elif c['type'] == 'tool_use': i = c['input']; print('DO ', c['name'], str(i.get('command') or i.get('file_path'))[:300], '' if 'command' in i else '| ' + str(i.get('new_string', ''))[:200].replace('\n', '⏎'))
        elif c['type'] == 'tool_result': print('  ->', str(c['content'])[:350].replace('\\n', '\n     '))
