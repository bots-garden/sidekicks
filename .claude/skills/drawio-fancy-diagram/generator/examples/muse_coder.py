"""The descriptions of demos/muse-coder/muse-coder-flow.* and muse-coder-tuning.*.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/muse_coder.py demos
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"
OUT = os.path.join(DEMOS, "muse-coder")

# ─── 1. How the agent works ──────────────────────────────────────────────────
d = Diagram("muse-coder-flow", "demos/muse-coder — how the agent works",
            "one request, one tool call per reply, done only when swift build and swift test agree (after the last edit)", height=700)
d.box(40, 140, 180, 120, "user", "🧑", "User", ["describes what they want", "terminal · -tui · editor"])
d.box(300, 140, 240, 130, "decider", "⚖️", "Directive or Inquiry?", ["Muse-Glimmer 30B · high", "add / fix / create → act", "explain / review → read only"], badge="★ triage")
d.box(900, 140, 260, 120, "agent", "💬", "Final answer", ["files changed · swift test: passed", "how to run it · in your language"])
d.box(300, 370, 240, 120, "agent", "🔍", "Research", ["Package.swift · git ls-files", "read_file · lsp (sourcekit-lsp)"])
d.box(600, 370, 220, 120, "agent", "🔧", "Act", ["edit_file / write_file", "one file per call"])
d.container(880, 330, 300, 220, "Validate · after EVERY edit")
d.chip(900, 368, 260, 44, "1 · swift build, warnings too")
d.chip(900, 422, 260, 44, "2 · swift test, after last edit")
d.chip(900, 476, 260, 44, "3 · swift run, new tools")
d.edge([(220, 200), (300, 200)], "request", at=(260, 228), lw=66)
d.edge([(540, 200), (900, 200)], "Inquiry", "read-only: no file changed", at=(720, 200))
d.edge([(420, 270), (420, 370)], "Directive", at=(420, 320), lw=80)
d.edge([(540, 430), (600, 430)])
d.edge([(820, 430), (880, 430)])
d.edge([(1030, 330), (1030, 260)], "all green", at=(1100, 295), lw=80)
d.edge([(1030, 550), (1030, 595), (710, 595), (710, 490)], "a step fails → fix the cause, run it again", at=(870, 595), dashed=True, color="#EF6C00")
d.edge([(1030, 140), (1030, 100), (130, 100), (130, 140)], "the result, verified in this session", at=(580, 100))
d.text(420, 530, "lsp references / rename: swift build --build-tests first,", 12, "#455A64", italic=True)
d.text(420, 548, "else the rename changes the definition only", 12, "#455A64", italic=True)
d.text(420, 590, "same failure 3× → stop, re-read the request,", 12, "#455A64", italic=True)
d.text(420, 608, "list the assumptions, change approach", 12, "#455A64", italic=True)
d.text(420, 650, "Commit only when asked — then without asking back", 12, "#455A64", italic=True)
d.text(420, 668, "(stage only the named files, own message, git status)", 12, "#455A64", italic=True)
d.write(OUT)

# ─── 2. The settings, chosen from the measurements ───────────────────────────
t = Diagram("muse-coder-tuning", "demos/muse-coder — settings chosen from the measurements",
            "real Swift requests on fresh git fixtures (AGENT_YOLO=true mm -p), the real binary run on fresh input", height=700)
t.box(30, 130, 250, 170, "agent", "🧪", "A · reasoning high", ["prompt v1, nine cases × 2", "17/18", "✗ todo: id reused after rm", "✗ lsp rename: definition only"])
t.box(325, 130, 250, 170, "data", "📉", "B · reasoning medium", ["same prompt, 3 long cases", "2/6 (high: 5/6)", "✗ newapp prints 3 5 24 (0/2)", "✗ todo: id reused · crash"])
t.box(620, 130, 250, 170, "agent", "⚙️", "C · rename, built package", ["old prompt, lsp rename", "2/2", "4 edits in 4 files", "✗ tests renamed by hand"])
t.box(915, 130, 250, 170, "decider", "✅", "D · build before rename", ["= agent.yaml, fresh package", "2/2 · 105–111 s", "swift build --build-tests", "6 edits in 5 files"], badge="★ shipped")
t.edge([(280, 215), (325, 215)])
t.edge([(575, 215), (620, 215)])
t.edge([(870, 215), (915, 215)])
t.text(600, 330, "long cases = feature · newapp (CLI) · todo (CLI with a JSON file), 2 runs each", 12, "#455A64", italic=True)
t.container(30, 370, 1140, 190, "kept from the start · in every series")
t.chip(50, 420, 260, 64, "parallel_tool_calls: false")
t.chip(330, 420, 260, 64, "commit without asking back")
t.chip(610, 420, 260, 64, "library target + thin executable")
t.chip(890, 420, 260, 64, "yolo: true (vibe coding)")
t.text(180, 510, "from earlier demos · not re-measured", 11.5, "#546E7A", italic=True)
t.text(460, 510, "commit: 2/2", 11.5, "#546E7A", italic=True)
t.text(740, 510, "8/8 packages followed it", 11.5, "#546E7A", italic=True)
t.text(1020, 510, "work in git: every change reviewable", 11.5, "#546E7A", italic=True)
t.text(600, 600, "Dropped: the lsp diagnostics step (never followed with gemma-coder, 0/54) — the workflow relies on swift build and swift test.", 12.5, "#455A64", italic=True)
t.text(600, 628, "Not measured: xhigh · a real interactive / ACP session · macOS · the final prompt on the 8 cases other than rename.", 12.5, "#455A64", italic=True)
t.text(600, 648, "Two runs per case: a small sample. Which quantisation is really loaded (Q5_K_M tag, Q4_K_M metadata) was not checked.", 12.5, "#455A64", italic=True)
t.write(OUT)
