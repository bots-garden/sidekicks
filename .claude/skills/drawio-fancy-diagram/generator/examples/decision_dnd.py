"""The description of demos/decision-dnd/decision-dnd-flow.*

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/decision_dnd.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"

d = Diagram("decision-dnd-flow", "demos/decision-dnd — the decider picks the spell",
            "a Go preGeneration hook asks the decision model, the Dungeon Master explains its choice", height=660)
d.box(40, 140, 190, 120, "user", "🧑", "Player", ["describes the situation", "terminal · -tui · editor"])
d.box(330, 140, 270, 120, "hook", "⚙️", "preGeneration hook", ["decision-chat-golang's hook (Go)", "go run . spell.yaml", "DECIDER_DUMP=.mm/decider"])
d.box(880, 140, 280, 120, "agent", "🤖", "Dungeon Master", ["Qwen3.5-4B · dungeon_master.yaml", "shows the data and the confidence"])
d.box(335, 400, 260, 140, "decider", "⚖️", "Decider · sidekick", ["LiquidAI d1-3B · spell.yaml", "POST /v1/systemone", "one choice, ~0.5 s"], badge="★ decides")
d.container(660, 380, 500, 200, "one choice question · spell.yaml")
d.chip(680, 420, 145, 46, "fireball", size=12.5)
d.chip(837, 420, 145, 46, "arcane_bolt", size=12.5)
d.chip(994, 420, 145, 46, "shield", size=12.5)
d.chip(758, 478, 145, 46, "misty_step", size=12.5)
d.chip(915, 478, 145, 46, "sleep", size=12.5)
d.text(910, 558, "spell: fireball (confidence 0.50)", 12, "#37474F", mono=True)
d.box(40, 410, 220, 120, "data", "📋", "Debug dump", [".mm/decider/", "<time>-spell.json"], title_size=15)
d.edge([(230, 200), (330, 200)], "situation", at=(280, 228), lw=84)
d.edge([(600, 200), (880, 200)], "situation + spell", "[context added by a hook]", at=(740, 200))
d.edge([(465, 260), (465, 400)], "mm -config spell.yaml -p", "← answers (JSON)", at=(575, 330), both=True)
d.edge([(595, 470), (660, 470)], dashed=True)
d.edge([(370, 260), (370, 320), (150, 320), (150, 410)], "one JSON per question", at=(260, 320), dashed=True, lw=160)
d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "advice: the spell, why, and how sure", at=(580, 100))
d.text(600, 625, "Change the spells in spell.yaml and the Dungeon Master's role in dungeon_master.yaml: the hook passes any answer on.", 12, "#455A64", italic=True)
d.write(os.path.join(DEMOS, "decision-dnd"))
