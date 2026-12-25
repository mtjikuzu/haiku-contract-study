"""last.py RUNDIR: the agent's closing message."""
import json, sys
print([json.loads(l) for l in open(sys.argv[1] + '/log.jsonl') if '"type":"result"' in l][-1].get('result', ''))
