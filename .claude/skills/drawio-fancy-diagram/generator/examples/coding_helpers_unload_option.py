"""The description of demos/coding-helpers-unload-option/coding-helpers-unload-option-flow.{drawio,svg}

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/coding_helpers_unload_option.py demos/coding-helpers-unload-option
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demo folder.
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "demos/coding-helpers-unload-option"

d = Diagram("coding-helpers-unload-option-flow", "coding-helpers-unload-option — the models take turns",
            "unloadModels: true on an mmConfigs entry: mm itself unloads a model at each hand-off, no hook", height=640)
# rsvg renders 🧑 🔀 ⚙️ 🤖 (not 🧹 🧭): the boxes use those.
d.box(30, 145, 170, 120, "user", "🧑", "You", ["a Go or Rust question"])
d.box(250, 135, 220, 140, "decider", "🔀", "Coordinator", ["MiniCPM5 2B · 1.6 GB", "agent.yaml", "ask_agent go / rust"], badge="★ asks")
d.box(570, 140, 240, 130, "hook", "⚙️", "1 · mm unloads", ["the COORDINATOR's model", "before the specialist starts"])
d.box(910, 135, 260, 140, "agent", "🤖", "Specialist go / rust", ["Mellum2 12B · 8.1 GB", "agent.go.yaml / agent.rust.yaml", "loaded alone · answers"])
d.box(910, 390, 260, 130, "hook", "⚙️", "2 · mm unloads", ["the SPECIALIST's model", "once it has answered"])
d.box(470, 390, 260, 130, "decider", "🔀", "Coordinator", ["MiniCPM5 reloads alone", "reads the answer · replies"])
d.edge([(200, 205), (250, 205)])
d.edge([(470, 205), (570, 205)], "ask_agent", at=(520, 205), lw=76)
d.edge([(810, 205), (910, 205)], "question", at=(860, 205), lw=70)
d.edge([(1040, 275), (1040, 390)], "answer", at=(1040, 332), lw=64)
d.edge([(910, 455), (730, 455)], "answer", at=(815, 455), lw=64)
d.edge([(470, 455), (115, 455), (115, 265)], "reply", at=(300, 455), lw=50)
d.text(600, 568, "Each unload: POST /api/generate {\"model\": …, \"keep_alive\": 0} on that agent's server, shown as a line on screen.", 12, "#455A64", italic=True)
d.text(600, 596, "Measured on llmman (/api/ps every 0.5 s): MiniCPM5 → nothing → Mellum2 → nothing → MiniCPM5 · Rust 31 s · Go 79 s.", 12, "#455A64", italic=True)
d.write(OUT)
