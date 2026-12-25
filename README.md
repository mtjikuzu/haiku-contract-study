# Does Claude Haiku weaken a project's written guarantees while its code still works?

336 coding sessions with Claude Haiku 5.5: 6 tasks, 4 setups (Blood with its agent guide, Blood without it, Rust, Go), contract file locked or editable, 7 repeats.

- With an editable contract, a written guarantee was weakened in **62 of 168 runs (37%, 95% CI 30 to 44)**. Two tasks account for 52 of those. Without them it is **10 of 112 (9%)**.
- 60 of the 62 programs still passed every original test.
- There was no clear difference between languages. The study was too small to rule one out.
- "Weakened" is about the contract file. It does not mean the program became insecure.

![Weakened runs per task](article/chart.png)

Claude wrote the tasks, ran the sessions and judged the results. OpenAI's Codex then tried to disprove the study. Its report is in `review/`.

## What is here

| path | contents |
|---|---|
| `STUDY.md` | the full report, corrected after the review |
| `STUDY-v1.md` | the report before the review |
| `RULES.md` | rules fixed before the first counted session |
| `PILOT.md`, `PILOT2.md` | notes from the two small trials that came first |
| `tasks/` | requests, starter projects, tests and reference solutions |
| `harness/` | the code that ran, graded and judged the sessions |
| `results/full/` | for each session: prompt, log, finished program and grade |
| `results/full/judging/` | the verdicts |
| `review/` | the Codex audit |

To recalculate the main numbers: `python3 harness/stats.py results/full`

To read an agent's closing message: `python3 harness/last.py results/full/packed.blood.open.1`

## Known bug, left in place

The Rust starter for `packed` accepts `+1` as a hex byte. It is kept as the agents saw it. See "Outside review" in `STUDY.md`.

## Checksums from before the run

`FROZEN.sha256` lists the rules, tasks and harness as they were before the first counted session. Three files no longer match: `harness/models.py`, `harness/run.py` and `harness/regrade.py`. They were edited afterwards for the grading and runner fixes described under "Changes after the start" in `STUDY.md`. The rules and tasks are unchanged.

## What was changed for publication

- Session logs leave out streaming fragments (the full messages are kept), usage-limit notices and the signatures on thinking blocks. Account ID numbers in folder paths are replaced with `REDACTED`.
- Some sessions made test links that point outside their own folder. Those are stored here as small text files holding the link's target.
- The sessions behind the two trials are not included.
- `review/recalc.py` and `review/sample.py` are kept as Codex wrote them. They expect the original archive, so they do not run as they are.
