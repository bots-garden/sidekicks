"""The descriptions of the two diagrams of blog/20261101-mm-as-a-lib.fr.md:
20261101-mm-as-a-lib-layers (from your app down to the model) and
20261101-mm-as-a-lib-apps (many everyday apps, one local coding agent).

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/mm_as_a_lib.py blog/assets
    for f in blog/assets/20261101-mm-as-a-lib-{layers,apps}.svg; do rsvg-convert -w 1200 -o "${f%.svg}.png" "$f"; done
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "blog/assets"

# ─── 1. The layers: your app → minime.js → the ACP SDK → mm -acp → the model ──
d = Diagram("20261101-mm-as-a-lib-layers", "Mini Me as a library, layer by layer",
            "your code calls three functions; the ACP SDK and mm do the rest", height=600)
d.text(310, 122, "your Node.js process", 14, "#607D8B", italic=True, bold=True)  # a container would fade the arrows
d.box(60, 140, 500, 100, "user", "💻", "Your app", ["agent.complete(…) · agent.stream(…) · onPermission"])
d.box(60, 270, 500, 90, "decider", "🧰", "lib/minime.js", ["Agent.start · complete · stream · reset · close"], title_size=15)
d.box(60, 390, 500, 100, "agent", "🔀", "@agentclientprotocol/sdk", ["client() · ndJsonStream · ActiveSession"], title_size=15)
d.box(700, 250, 230, 160, "agent", "🤖", "mm -acp", ["Mini Me, a child process", "agent.yaml: tools, skills…"])
d.box(1000, 260, 170, 140, "data", "💬", "Model", ["llmman, llama.cpp,", "Ollama, DMR…"], title_size=15)
d.edge([(310, 240), (310, 270)])
d.edge([(310, 360), (310, 390)])
d.edge([(560, 440), (630, 440), (630, 330), (700, 330)], "ACP", "JSON-RPC on stdin/stdout", at=(630, 385), both=True, lw=170)
d.edge([(930, 330), (1000, 330)], both=True)
d.text(600, 565, "no network, no port: two pipes between your process and mm", 12.5, "#455A64", italic=True)
d.write(OUT)

# ─── 2. The perspectives: everyday apps on one local coding agent ────────────
d = Diagram("20261101-mm-as-a-lib-apps", "One local coding agent, many everyday apps",
            "each app speaks ACP to a Mini Me agent; the model stays on your machine", height=640)
apps = [
    (40, 110, "📋", "Notes app", ["\"turn my notes", "into a table\""]),
    (40, 260, "💬", "Family chat bot", ["\"rename the holiday", "photos by date\""]),
    (40, 410, "🔍", "Spreadsheet", ["\"chart this CSV", "for me\""]),
    (900, 110, "⚙️", "Home automation", ["\"write the rule:", "lights off at 11 pm\""]),
    (900, 260, "🧑", "Learning app", ["\"explain my code,", "step by step\""]),
    (900, 410, "⚖️", "Small business tool", ["\"fix the invoice", "export script\""]),
]
for x, y, icon, title, lines in apps:
    d.box(x, y, 260, 110, "user", icon, title, lines, title_size=15)
d.box(470, 230, 260, 170, "decider", "🤖", "Mini Me", ["writes and runs code", "asks before acting", "local model"], badge="★ ACP agent")
for x, y, *_ in apps:
    if x < 600:
        d.edge([(x + 260, y + 55), (400, y + 55), (400, 315), (470, 315)], both=True)
    else:
        d.edge([(x, y + 55), (800, y + 55), (800, 315), (730, 315)], both=True)
d.text(600, 560, "the app asks in plain words; the agent writes the script, asks permission, runs it, reports back", 12.5, "#455A64", italic=True)
d.write(OUT)
