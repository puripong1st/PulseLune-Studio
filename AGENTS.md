# PulseLune Studio engineering rules

## Mandatory Markdown handoff for every upgrade

1. Before editing, read [HANDOFF.md](HANDOFF.md), [phase index](docs/phases/README.md), the active phase, relevant ADRs and the files on disk. Verify the current build separately from the source. Never assume the previous chat is available.
2. Before each upgrade, fix, refactor, UI, settings, installer, skill or documentation change, create or update the relevant phase Markdown with the request, scope, dependencies, risks and measurable acceptance checks. Give new phases their own numbered file and index link. Log cross-project changes in [docs/PROGRESS.md](docs/PROGRESS.md).
3. At each meaningful checkpoint, failed test, blocker, change of direction, pause and completion, update the affected phase and HANDOFF.md and append a dated entry to docs/PROGRESS.md. Record changed paths, actual behavior, test commands, results, environment, limitations, rollback and the next concrete action. Preserve prior history. Label planned, implemented, tested and released work separately. Never mark an untested feature passed.
4. Before handing off, verify links and consistency against the source and artifacts. Document unrun tests and reasons. If interrupted, reconcile disk state and repair stale notes first on resume. Write for another AI without chat access. Use Thai for explanations, keep exact identifiers and relative links. Never log credentials, pairing codes or private data.
5. Keep architecture decisions in docs/adr and vocabulary in GLOSSARY.md. Use .agents/skills/karpathy-guidelines/SKILL.md for coding and review. Keep changes focused and verify acceptance criteria.

Read `.agents/skills/low-resource-engineering/SKILL.md` before changing any runtime component.

The gaming PC is the constrained side. Minimize its CPU, GPU, RAM, disk I/O and wakeups first. The streaming PC may use available resources to preserve stream quality, while keeping OBS responsive. Measure both sides independently. Preserve upstream licenses and keep original projects unchanged.

Run relevant tests and report measured results, hardware and limitations. Keep settings persistent and secrets out of exports. Do not claim end-to-end compatibility without a real two-PC test.
