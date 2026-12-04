"""The description of demos/decision-chat/decision-chat-flow.*.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/decision_chat.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"
d = Diagram("decision-chat-flow", "demos/decision-chat — a decider reads the question first",
            "a preGeneration hook asks the decision model, then hands its answers to the chat model", height=640)
d.box(40, 140, 190, 120, "user", "🧑", "User", ["asks a question", "terminal · -tui · editor"])
d.box(330, 140, 250, 120, "hook", "⚙️", "preGeneration hook", ["hooks/ask-decider.js", "decider failed → question alone"])
d.box(880, 140, 280, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B · no tools", "system: what to do with each answer"])
d.box(330, 360, 250, 140, "decider", "⚖️", "Decider", ["LiquidAI d1-3B · agent.decider.yaml", "POST /v1/systemone", "one forward pass, ~0.5 s"], badge="★ decides")
d.container(650, 340, 510, 180, "3 typed questions · agent.decider.yaml")
d.chip(680, 380, 140, 50, "level · choice")
d.chip(840, 380, 140, 50, "hurry · noul")
d.chip(1000, 380, 140, 50, "upset · noul")
d.text(905, 465, "level: beginner (confidence 0.94)", 12, "#37474F", mono=True)
d.text(905, 484, "hurry: no (0.03) · upset: no (0.03)", 12, "#37474F", mono=True)
d.text(905, 506, "what the chat model reads under the question", 10.5, "#78909C", italic=True)
d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
d.edge([(580, 200), (880, 200)], "question + answers", "[context added by a hook]", at=(730, 200))
d.edge([(455, 260), (455, 360)], "question alone", "← answers (JSON)", at=(545, 310), both=True)
d.edge([(580, 430), (650, 430)], dashed=True)
d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "answer, shaped by the decider's reading", at=(600, 100))
d.text(600, 572, "Change the questions in agent.decider.yaml and the rules in agent.yaml's system prompt:", 12.5, "#455A64", italic=True)
d.text(600, 592, "the hook passes every answer on, whatever its name and type.", 12.5, "#455A64", italic=True)
d.write(os.path.join(DEMOS, "decision-chat"))
