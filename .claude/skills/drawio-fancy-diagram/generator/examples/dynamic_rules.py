"""The description of demos/dynamic-rules/dynamic-rules-flow.*.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/dynamic_rules.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"
d = Diagram("dynamic-rules-flow", "demos/dynamic-rules — only the rules a question needs",
            "WIP experiment: a short system prompt, and a preGeneration hook that adds the matching rules next to the question",
            height=700)
d.box(40, 140, 190, 120, "user", "🧑", "User", ["asks for some Go code", "terminal · -tui · editor"])
d.box(330, 140, 250, 120, "hook", "⚙️", "preGeneration hook", ["hooks/pick-rules.py", "keywords found in the question"], badge="★ picks the rules")
d.box(880, 140, 280, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B · short system prompt", "unchanged → stays in the cache"])
d.container(250, 340, 410, 170, "rules/*.md · one rule per file, with keywords")
d.chip(270, 390, 72, 44, "errors", size=12)
d.chip(348, 390, 72, 44, "logging", size=12)
d.chip(426, 390, 72, 44, "tests", size=12)
d.chip(504, 390, 72, 44, "http", role="hook", size=12)
d.chip(582, 390, 72, 44, "config", size=12)
d.text(455, 470, "keywords: http, request, api, client, url…", 11.5, "#37474F", mono=True)
d.text(455, 490, "the same files serve as skills (agent.skills.yaml)", 10.5, "#78909C", italic=True)
d.container(720, 340, 440, 170, "what the model reads for this question")
d.text(940, 382, "Write a Go function that calls an HTTP API…", 11.5, "#37474F", mono=True)
d.text(940, 406, "[context added by a hook]", 11.5, "#E65100", mono=True, bold=True)
d.text(940, 426, "# Rule: http — NewRequestWithContext, Timeout", 11.5, "#37474F", mono=True)
d.text(940, 450, "[reminder]  … a last line with only: — Rook", 11.5, "#0277BD", mono=True)
d.text(940, 480, "turnReminder: the rule that always applies", 10.5, "#78909C", italic=True)
d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
d.edge([(580, 200), (880, 200)], "question + its rules", "[context added by a hook]", at=(730, 200))
d.edge([(455, 260), (455, 340)], "reads keywords", "← the rules that match", at=(550, 300), both=True)
d.edge([(1020, 260), (1020, 340)], dashed=True)
d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "Go code that follows the rules — Rook", at=(600, 100))
d.chip(40, 560, 360, 48, "hook · 104 tokens, 223 with the http rule", role="hook", size=12.5)
d.chip(420, 560, 360, 48, "skills · 632, then 832 after read_skill", size=12.5)
d.chip(800, 560, 360, 48, "static · ~500, every rule applied everywhere", size=12.5)
d.text(600, 640, "prompt_tokens of the first model call (Qwen3.5 4B): a question no rule concerns costs nothing,", 12.5, "#455A64", italic=True)
d.text(600, 660, "and the system prompt never changes, so the server keeps it in its prompt cache.", 12.5, "#455A64", italic=True)
d.write(os.path.join(DEMOS, "dynamic-rules"))
