"""The descriptions of demos/memory-skills/memory-skills-flow.* and
demos/memory-skills-2/memory-skills-2-flow.*.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/memory_skills.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"


def memory_file(d):
    d.container(680, 360, 480, 170, ".mm/memory.md · one fact per line")
    d.text(920, 404, "# Memory", 12, "#37474F", mono=True, bold=True)
    d.text(920, 430, "- Sam is the user.", 12, "#37474F", mono=True)
    d.text(920, 452, "- Prefers answers in French.", 12, "#37474F", mono=True)
    d.text(920, 474, "- Release tags are rel-YYYY.MM.", 12, "#37474F", mono=True)
    d.text(920, 506, "a plain file: read it, correct it, delete it", 10.5, "#78909C", italic=True)


# --- v1: recall reads the file ---------------------------------------------------
d = Diagram("memory-skills-flow", "demos/memory-skills — a memory made of three small skills",
            "WIP experiment: the agent keeps .mm/memory.md itself, through skills — no mm code", height=680)
d.box(40, 140, 190, 120, "user", "🧑", "User", ["\"remember…\", \"forget…\"", "or a question"])
d.box(330, 140, 250, 120, "agent", "🤖", "Jay", ["Qwen3.5-4B", "read_file · write_file · edit_file"])
d.container(680, 110, 480, 180, "skills · .mm/skills/")
d.chip(705, 160, 135, 50, "remember", role="hook")
d.chip(853, 160, 135, 50, "recall", role="decider")
d.chip(1001, 160, 135, 50, "forget", role="hook")
d.text(772, 238, "add / replace a line", 10.5, "#78909C", italic=True)
d.text(920, 238, "read the file", 10.5, "#78909C", italic=True)
d.text(1068, 238, "remove a line", 10.5, "#78909C", italic=True)
memory_file(d)
d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
d.edge([(580, 200), (680, 200)], "read_skill", at=(630, 228), lw=82)
d.edge([(920, 290), (920, 360)], "read_file · edit_file", "only through a skill", at=(1040, 325), both=True)
d.edge([(455, 140), (455, 100), (135, 100), (135, 140)], "the answer", at=(295, 100))
d.container(40, 360, 560, 170, "what this way shows")
d.text(320, 404, "The memory reaches the model only when recall is called.", 12.5, "#37474F")
d.text(320, 430, "Asked about you or the project, Jay calls recall: 8/8 right.", 12.5, "#37474F")
d.text(320, 456, "Any other question: the memory is not read —", 12.5, "#37474F")
d.text(320, 480, "French in 4 of the 7 answers after it was saved.", 12.5, "#E65100", bold=True)
d.text(600, 600, "Qwen3.5 4B on llama.cpp, temperature 0 · each question a new conversation (-p)", 12.5, "#455A64", italic=True)
d.text(600, 622, "the next step, memory-skills-2: the memory always in the prompt", 12.5, "#455A64", italic=True)
d.write(os.path.join(DEMOS, "memory-skills"))

# --- v2: the memory in the system prompt -------------------------------------------
d = Diagram("memory-skills-2-flow", "demos/memory-skills-2 — the memory always in the prompt",
            "WIP experiment: agentsMd.path reads .mm/memory.md into the system prompt — no mm code", height=680)
d.box(40, 140, 190, 120, "user", "🧑", "User", ["\"remember…\", \"forget…\"", "or a question"])
d.box(330, 140, 250, 120, "agent", "🤖", "Jay", ["Qwen3.5-4B", "the memory in its system prompt"])
d.container(680, 110, 480, 180, "skills · .mm/skills/")
d.chip(705, 160, 135, 50, "remember", role="hook")
d.chip(853, 160, 135, 50, "recall", role="decider")
d.chip(1001, 160, 135, 50, "forget", role="hook")
d.text(772, 238, "add / replace a line", 10.5, "#78909C", italic=True)
d.text(920, 238, "no tool: answer", 10.5, "#78909C", italic=True)
d.text(920, 254, "from the prompt", 10.5, "#78909C", italic=True)
d.text(1068, 238, "remove a line", 10.5, "#78909C", italic=True)
memory_file(d)
d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
d.edge([(580, 200), (680, 200)], "read_skill", at=(630, 228), lw=82)
d.edge([(1068, 290), (1068, 360)], "edit_file", at=(1110, 325), lw=70)
d.edge([(680, 445), (455, 445), (455, 260)], "agentsMd.path", "at the start of every conversation", at=(567, 445), lw=200)
d.edge([(455, 140), (455, 100), (135, 100), (135, 140)], "the answer", at=(295, 100))
d.chip(40, 560, 360, 48, "French in 7 of 7 answers after it was saved", role="decider", size=12.5)
d.chip(420, 560, 360, 48, "8/8 right · no fact lost in 6 writes", size=12.5)
d.chip(800, 560, 360, 48, "~10 tokens a fact, on every call — cached", size=12.5)
d.text(600, 640, "Read at the start of a conversation, never in the middle: the prompt cache holds. Same skills as memory-skills.", 12.5, "#455A64", italic=True)
d.write(os.path.join(DEMOS, "memory-skills-2"))
