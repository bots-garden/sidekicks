"""The descriptions of dev.team/dev-team-*.{drawio,svg}

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/dev_team.py dev.team
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the dev.team folder (default: the repo's dev.team/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "dev.team"

# ─── 1. Who does what: the coordinator's three routes ─────────────────────────
d = Diagram("dev-team-flow", "dev.team — a coordinator and four specialists",
            "the coordinator picks a route and calls each agent with ask_agent, one at a time", height=720)
# rsvg renders 🔀 💬 🛠️ 🔎 📘 💻 🧑 (not 🧭 📝 📂): the boxes use those.
d.box(40, 150, 180, 120, "user", "🧑", "You", ["a request", "Zed or mm -tui · workspace/"])
d.box(300, 140, 250, 140, "decider", "🔀", "Coordinator", ["Qwen3.5-4B · agent.yaml", "only tool: ask_agent", "picks route A, B or C"], badge="★ routes")
d.container(620, 90, 550, 400, "route A — code to write or change (in order)")
d.box(650, 130, 230, 110, "agent", "💬", "1 · Reformulator", ["Gemma 4 12B", "task brief · ask_user"], title_size=15)
d.box(910, 130, 230, 110, "agent", "🛠️", "2 · Coder", ["Mellum2 12B", "bash · files · tests"], title_size=15)
d.box(780, 290, 230, 110, "agent", "🔎", "3 · Reviewer", ["Gemma 4 12B", "tests · VERDICT"], title_size=15)
d.text(895, 450, "VERDICT: FAIL → the coder fixes ONCE → the reviewer again", 12, "#455A64", italic=True)
d.edge([(880, 185), (910, 185)])
d.edge([(1025, 240), (1025, 265), (930, 265), (930, 290)], "brief + report", at=(1060, 265), lw=110)
d.box(650, 550, 230, 110, "agent", "📘", "Tutor", ["Mellum2 12B", "mini tutorials · save_answer"], title_size=15)
d.text(765, 530, "route B — a question, a lesson", 12.5, "#607D8B", italic=True, bold=True)
d.box(940, 550, 230, 110, "agent", "🔎", "Reviewer", ["review existing code", "no change"], title_size=15)
d.text(1055, 530, "route C — only a review", 12.5, "#607D8B", italic=True, bold=True)
d.box(40, 440, 220, 120, "data", "💻", "workspace/", ["your project", "a git repo: git diff"], title_size=15)
d.edge([(220, 210), (300, 210)], "request", "← report", at=(260, 238), lw=76, both=True)
d.edge([(550, 180), (620, 180)], "A", at=(585, 180), lw=30)
d.edge([(425, 280), (425, 605), (650, 605)], "B", at=(425, 440), lw=30)
d.edge([(550, 250), (590, 250), (590, 690), (1055, 690), (1055, 660)], "C", at=(830, 690), lw=30)
d.edge([(620, 470), (260, 500)], "reads · changes · tests", at=(330, 494), dashed=True, lw=150)
d.write(OUT)

# ─── 2. Memory: one model loaded at a time ────────────────────────────────────
m = Diagram("dev-team-memory", "dev.team — one model in memory at a time",
            "two hooks of the coordinator unload a model at each hand-off; llmman reloads on the next request", height=600)
m.box(40, 140, 230, 130, "decider", "🔀", "Coordinator", ["Qwen3.5-4B · 3.4 GB", "decides: ask_agent coder"], badge="★ asks")
m.box(400, 140, 260, 130, "hook", "⚙️", "preAsk hook", ["node hooks/unload.js self", "unloads the 4B", "before the agent starts"])
m.box(790, 140, 370, 130, "agent", "🛠️", "Team member", ["Mellum2 12B · 8.1 GB  or  Gemma 4 12B · 7.3 GB", "loaded alone · does the work"])
m.box(790, 380, 370, 130, "hook", "⚙️", "postAsk hook", ["node hooks/unload.js asked", "unloads the 12B", "before the coordinator reads"])
m.box(40, 380, 230, 130, "decider", "🔀", "Coordinator", ["the 4B reloads alone", "reads the answer · next step"])
m.edge([(270, 205), (400, 205)], "ask_agent", at=(335, 233), lw=80)
m.edge([(660, 205), (790, 205)], "keep_alive: 0", "POST /api/generate", at=(725, 205), lw=110)
m.edge([(975, 270), (975, 380)], "answer", at=(1010, 325), lw=70)
m.edge([(790, 445), (270, 445)], "answer, then", "the 4B reloads", at=(530, 445), lw=120)
m.text(600, 560, "Peak: one 12B model (~8 GB + KV cache at 32k) — reformulator & reviewer share Gemma, coder & tutor share Mellum2.", 12, "#455A64", italic=True)
m.write(OUT)

# ─── 3. The sandbox: agents read-only, code read-write ────────────────────────
x = Diagram("dev-team-sandbox", "dev.team — the agents are read-only in the sandbox",
            "sbxenv.yaml mounts workspace/ read-write and team/ read-only; the env file itself is never mounted", height=640)
x.box(40, 140, 300, 150, "user", "💻", "dev.team/ on the host", ["sbxenv.yaml · start-zed.sh · stop-zed.sh", "README · diagrams", "never mounted"])
x.container(420, 90, 750, 470, "sandbox zed-dev-team (sbx env create)")
x.box(460, 140, 300, 150, "agent", "🔀", "mm -acp (Zed) / mm -tui", ["AGENT_CONFIG =", "<dev.team>/team/agent.yaml", "cwd = workspace/"])
x.box(840, 140, 300, 150, "hook", "🛡️", "team/  ·  read-only", ["agent*.yaml · hooks/", "mm reads them", "nothing can rewrite them"], badge="readOnly: true")
x.box(840, 360, 300, 150, "data", "🧰", "workspace/  ·  read-write", ["your project (a git repo)", ".mm/ sessions and traces", "Zed opens this folder"])
x.edge([(340, 215), (420, 215)], "creates", at=(380, 243), lw=70)
x.edge([(760, 200), (840, 200)], "reads", at=(800, 228), lw=60)
x.edge([(610, 290), (610, 435), (840, 435)], "reads · writes · runs", at=(700, 435), lw=150)
x.text(605, 600, "start-zed.sh: sbx env create --env-arg DEV_TEAM_DIR=$PWD, then zed --new ssh://zed-dev-team.sbx$PWD/workspace", 12, "#455A64", italic=True)
x.write(OUT)
