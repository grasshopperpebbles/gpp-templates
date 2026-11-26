# Project Logging System

(Managed by gpp logs install)

## Two-Tier Logging System

GPP uses a **two-tier logging system**:

1. **Root-level logs** (`logs/` at project root) - For overall project tasks, cross-platform work, and project-wide decisions
2. **Platform-level logs** (`apps/<platform>/logs/`) - For platform-specific development tasks

**Important:** When working on a specific platform (e.g., `apps/strapi-dev`), log your work in that platform's `logs/` directory, not the root `logs/` directory.

This project uses a **4-log system**. Whenever you make a meaningful change, update **all four files** together.

## The 4 required logs

1. `logs/TODO.md` — Work queue + status
2. `logs/CHANGELOG.md` — Changelog (human-readable)
3. `logs/DEVELOPMENT.md` — Session-by-session engineering notes
4. `logs/STRATEGY_NOTES.md` — Architecture decisions, non-obvious reasoning, gotchas

## Reading and writing the logs

If the `gpp-memory` MCP tools are available, use them instead of opening the log files:

- Start a session with `memory.context`. Don't read the log files to get oriented.
- Use `memory.search` and `memory.read` to find anything else.
- Record work with `memory.record`, and tick off a finished TODO item with `memory.done`.
- If your MCP setup is per user (Codex, Windsurf), pass `projectRoot` with the project's folder.

Without these tools, read and edit the files as described below.

## Non-negotiable rules

- **Update ALL 4 logs together at EVERY step** — before work, during work, after each sub-task, after completion, and at end of session. There is NO scenario where only one log is updated, even if the change seems small.
- **MANDATORY TESTING:** When a task is "done", you MUST run the relevant tests/validation first, SHOW the test output to the user (do NOT just claim tests pass), and record the exact commands + results in `DEVELOPMENT.md`.
- **AUTO-COMMIT:** After task completion (post-user-approval) and at end of session, automatically stage and commit all changes with a descriptive message. Do not wait to be asked.
- **End of session** is triggered when the user explicitly says they are done (e.g., "that's all", "I'm done", "ending session", "wrapping up"). Update ALL 4 logs and auto-commit.
- **Root-level logs** are for project-wide tasks, cross-platform work, and overall project decisions.
- **Platform-level logs** (in `apps/<platform>/logs/`) are for platform-specific development.
- Keep logs **project-scoped** (this is for your project, not the gpp-cli tool).
- Archive logs when they exceed **1,000 lines** or **50KB**.

## Session summary format (append to DEVELOPMENT.md)

```
## SESSION SUMMARY - YYYY-MM-DD

**Session Focus:** <one sentence>

**Started With:**
- ...

**What We Accomplished:**
1. ...

**Commands / Verification:**
- ...

**Status:** <IN PROGRESS | COMPLETE>

**Next Session Should Work On:**
- ...

**Logs Updated:**
- TODO.md
- CHANGELOG.md
- DEVELOPMENT.md
- STRATEGY_NOTES.md
```

## Archiving

When a log crosses the archive threshold:
- Move older sections into a file in the matching `*_archives/` folder.
- Leave a short pointer in the main log (what range was archived + where).
- Do **not** rewrite history; archive as-is.

## Archive Management

**IMPORTANT:** Run capacity check BEFORE updating any log files.

```bash
# Check if archiving is needed (read-only)
node logs/archive_logs.mjs

# Perform archiving BEFORE updating logs
node logs/ensure_log_capacity.mjs

# Or use gpp CLI
gpp logs capacity --dry-run  # Check
gpp logs capacity            # Archive
```
