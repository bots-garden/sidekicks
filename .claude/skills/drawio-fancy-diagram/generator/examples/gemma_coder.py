"""The descriptions of demos/gemma-coder/gemma-coder-flow.* and gemma-coder-tuning.*.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/gemma_coder.py demos
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"
OUT = os.path.join(DEMOS, "gemma-coder")

# ─── 1. How the agent works ──────────────────────────────────────────────────
d = Diagram("gemma-coder-flow", "demos/gemma-coder — how the agent works",
            "one request, one tool call per reply, done only when gopls, gofmt, the build and the tests agree", height=680)
d.box(40, 140, 180, 120, "user", "🧑", "User", ["describes what they want", "terminal · -tui · editor"])
d.box(300, 140, 240, 130, "decider", "⚖️", "Directive or Inquiry?", ["Gemma 4 26B-A4B · thinking on", "add / fix / create → act", "explain / review → read only"], badge="★ triage")
d.box(900, 140, 260, 120, "agent", "💬", "Final answer", ["files changed · go test: ok", "how to run it · in your language"])
d.box(300, 370, 240, 120, "agent", "🔍", "Research", ["go.mod · git ls-files · read_file", "lsp definition / references"])
d.box(600, 370, 220, 120, "agent", "🔧", "Act", ["edit_file / write_file", "one file per call"])
d.container(880, 330, 300, 270, "Validate · asked after EVERY edit")
d.chip(900, 368, 260, 44, "1 · lsp diagnostics — 0/54 runs")
d.chip(900, 422, 260, 44, "2 · gofmt -l . — 3/18 runs")
d.chip(900, 476, 260, 44, "3 · go build ./...")
d.chip(900, 530, 260, 44, "4 · go test ./...")
d.edge([(220, 200), (300, 200)], "request", at=(260, 228), lw=66)
d.edge([(540, 200), (900, 200)], "Inquiry", "read-only: no file changed", at=(720, 200))
d.edge([(420, 270), (420, 370)], "Directive", at=(420, 320), lw=80)
d.edge([(540, 430), (600, 430)])
d.edge([(820, 430), (880, 430)])
d.edge([(1030, 330), (1030, 260)], "all green", at=(1100, 295), lw=80)
d.edge([(1030, 600), (1030, 635), (710, 635), (710, 490)], "a step fails → fix the cause, run it again", at=(870, 635), dashed=True, color="#EF6C00")
d.edge([(1030, 140), (1030, 100), (130, 100), (130, 140)], "the result, verified in this session", at=(580, 100))
d.text(420, 530, "same failure 3× → stop, re-read the request,", 12, "#455A64", italic=True)
d.text(420, 548, "list the assumptions, change approach", 12, "#455A64", italic=True)
d.text(420, 590, "Commit only when asked — then without asking back", 12, "#455A64", italic=True)
d.text(420, 608, "(stage only the named files, own message, git status)", 12, "#455A64", italic=True)
d.write(OUT)

# ─── 2. The settings, chosen from the measurements ───────────────────────────
t = Diagram("gemma-coder-tuning", "demos/gemma-coder — settings chosen from the measurements",
            "one change at a time, re-measured on real Go requests (AGENT_YOLO=true mm -p, fresh fixtures)", height=680)
t.box(30, 130, 250, 170, "data", "🧪", "A · thinking off", ["prompt v1, Gemma's default", "16/18 on 9 cases × 2", "✗ restyled the existing tests", "✗ edit / write loops"])
t.box(325, 130, 250, 170, "data", "📋", "B · + two rules", ["keep existing tests · main.go", "long cases: 5/9", "✗ both rules ignored", "✗ broken calls, runaway args"])
t.box(620, 130, 250, 170, "agent", "⚙️", "C · thinking on", ["max_tokens 16k → 32k", "long cases: 7/9", "✓ existing tests kept 3/3", "✗ claimed a pass after an edit"])
t.box(915, 130, 250, 170, "decider", "✅", "D · + test after last edit", ["= agent.yaml", "16/18 on 9 cases × 2", "✗ 1 malformed edit_file call", "✗ 1 API: DELETE → 404"], badge="★ shipped")
t.edge([(280, 215), (325, 215)])
t.edge([(575, 215), (620, 215)])
t.edge([(870, 215), (915, 215)])
t.text(600, 330, "long cases = feature · newapp (CLI) · webapi (REST), 3 runs each", 12, "#455A64", italic=True)
t.container(30, 370, 1140, 190, "kept from the start · in every series")
t.chip(50, 420, 260, 64, "parallel_tool_calls: false")
t.chip(330, 420, 260, 64, "commit without asking back")
t.chip(610, 420, 260, 64, "gopls: rename via lsp")
t.chip(890, 420, 260, 64, "yolo: true (vibe coding)")
t.text(180, 510, "from earlier demos · not re-measured", 11.5, "#546E7A", italic=True)
t.text(460, 510, "gemini-style 0/2 → here 4/4", 11.5, "#546E7A", italic=True)
t.text(740, 510, "rename 4/4 · diagnostics 0/54", 11.5, "#546E7A", italic=True)
t.text(1020, 510, "work in git: every change reviewable", 11.5, "#546E7A", italic=True)
t.text(600, 600, "Still open: a malformed edit_file call ends the run instead of going back to the model (once in B, C and D);", 12.5, "#455A64", italic=True)
t.text(600, 620, "thinking on slows the short cases (explain 8–9 s → 21–36 s). Two or three runs per case: a small sample.", 12.5, "#455A64", italic=True)
t.write(OUT)
