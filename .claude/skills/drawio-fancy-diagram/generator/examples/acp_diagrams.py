"""The descriptions of the six ACP diagrams of the blog (blog/assets/acp-*.{drawio,svg}):
acp-problem, acp-mcp, acp-permission, acp-client-services (for
20261031-acp-from-scratch.fr.md) and acp-bash-architecture, acp-bash-loop (for
20261031-acp-bash-jq.fr.md). The sequence diagram is in acp_sequence.py.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/acp_diagrams.py blog/assets
    for f in blog/assets/acp-{problem,mcp,permission,client-services,bash-architecture,bash-loop}.svg; do
      rsvg-convert -w 1200 -o "${f%.svg}.png" "$f"; done
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "blog/assets"

# ─── 1. The problem: editors × agents ─────────────────────────────────────────
d = Diagram("acp-problem", "Editors × agents: from a multiplication to an addition",
            "without a protocol every pair needs its own integration; with ACP each side implements it once", height=560)
d.container(40, 100, 540, 400, "without ACP: one integration per pair")
d.container(620, 100, 540, 400, "with ACP: one implementation per side")
EDITORS, AGENTS = ["Zed", "JetBrains", "Neovim"], ["Gemini CLI", "Claude Code", "Mini Me"]
YS = [160, 260, 360]
for y, e in zip(YS, EDITORS):
    d.chip(70, y, 130, 46, e, role="user")
    d.chip(650, y, 130, 46, e, role="user")
for y, a in zip(YS, AGENTS):
    d.chip(410, y, 140, 46, a, role="agent")
    d.chip(990, y, 140, 46, a, role="agent")
for ye in YS:
    for ya in YS:
        d.line([(200, ye + 23), (410, ya + 23)], color="#78909C", width=1.6, dashed=False)
d.box(830, 218, 120, 130, "decider", "🔀", "ACP", ["one protocol"])
for y in YS:
    d.line([(780, y + 23), (830, 283)], color="#6A1B9A", width=2, dashed=False)
    d.line([(950, 283), (990, y + 23)], color="#6A1B9A", width=2, dashed=False)
d.text(310, 465, "3 editors × 3 agents = 9 integrations", 13.5, "#455A64", bold=True)
d.text(890, 465, "3 editors + 3 agents = 6 implementations", 13.5, "#4A148C", bold=True)
d.write(OUT)

# ─── 2. Who talks to whom: ACP and MCP ────────────────────────────────────────
d = Diagram("acp-mcp", "ACP and MCP are complementary",
            "ACP links the editor to the agent; MCP gives the agent tools", height=580)
d.box(40, 190, 230, 150, "user", "💻", "Editor (client)", ["Zed, JetBrains…", "launches the agent"])
d.box(480, 180, 260, 170, "decider", "🤖", "Agent", ["Mini Me", "a subprocess of the editor"], badge="★ ACP agent")
d.box(900, 100, 260, 130, "hook", "⚙️", "MCP servers", ["tools for the agent", "listed in session/new"])
d.box(900, 300, 260, 130, "data", "💬", "Model", ["OpenAI-compatible API", "llama.cpp, DMR…"])
d.chip(505, 450, 210, 50, "stderr: logs, banner")
d.edge([(270, 265), (480, 265)], "ACP", "JSON-RPC over stdin/stdout", at=(375, 265), both=True)
d.edge([(740, 225), (820, 225), (820, 165), (900, 165)], "MCP", at=(820, 195), lw=50, both=True)
d.edge([(740, 305), (820, 305), (820, 365), (900, 365)], both=True)
d.edge([(610, 350), (610, 450)], dashed=True, color="#78909C")
d.text(375, 395, "stdout carries only protocol messages,", 12, "#455A64", italic=True)
d.text(375, 413, "one JSON message per line", 12, "#455A64", italic=True)
d.write(OUT)

# ─── 3. A permission request ──────────────────────────────────────────────────
d = Diagram("acp-permission", "A permission request, step by step",
            "the agent asks the editor before running a sensitive tool, and waits for the answer", height=560)
d.box(40, 240, 210, 120, "agent", "🔧", "tool_call", ["status: pending", "agent → editor (notification)"], title_size=15)
d.box(310, 225, 260, 150, "decider", "🛡️", "request_permission", ["agent → editor (request)", "the tool call + 4 options"], title_size=15)
d.box(630, 240, 200, 120, "user", "🧑", "Permission dialog", ["the user picks", "an option"], title_size=15)
d.box(920, 120, 240, 130, "agent", "✅", "Allowed", ["allow_once · allow_always", "the tool runs", "tool_call_update: completed"], title_size=15)
d.box(920, 350, 240, 130, "data", "🛑", "Rejected", ["reject_once · reject_always", "the tool does not run", "tool_call_update: failed"], title_size=15)
d.edge([(250, 300), (310, 300)])
d.edge([(570, 300), (630, 300)])
d.edge([(830, 300), (875, 300), (875, 185), (920, 185)])
d.edge([(875, 300), (875, 415), (920, 415)])
d.text(600, 425, "the editor answers with the same id: {outcome: selected, optionId}", 12.5, "#455A64", italic=True)
d.text(600, 510, "\"always\" is up to the agent: Mini Me remembers it per tool name, for the session", 12.5, "#455A64", italic=True)
d.write(OUT)

# ─── 4. The client's services: fs and terminal ────────────────────────────────
d = Diagram("acp-client-services", "The editor's services: files and terminals",
            "only if the editor declared them at initialize; the agent is never obliged to use them", height=560)
d.text(320, 120, "the editor (client)", 14, "#607D8B", italic=True, bold=True)  # a container would fade the arrowheads
d.box(80, 140, 480, 130, "user", "📋", "fs", ["fs/read_text_file · fs/write_text_file", "sees unsaved buffers, shows writes at once"])
d.box(80, 320, 480, 140, "user", "💻", "terminal", ["terminal/create · output · wait_for_exit · kill · release", "the user watches the command run in the editor"])
d.box(870, 160, 270, 280, "agent", "🤖", "Agent", ["asks the editor", "instead of doing it itself"])
d.edge([(870, 205), (560, 205)], "fs/*", "requests agent → editor", at=(715, 205))
d.edge([(870, 390), (560, 390)], "terminal/*", "requests agent → editor", at=(715, 390))
d.text(600, 535, "Mini Me today runs its tools itself and reports them with tool_call updates", 12.5, "#455A64", italic=True)
d.write(OUT)

# ─── 5. The bash client: who is connected to what ─────────────────────────────
d = Diagram("acp-bash-architecture", "Talking to Mini Me with bash and jq",
            "one bash process drives mm -acp through a coprocess: two file descriptors, one JSON line per message", height=580)
d.box(40, 190, 260, 160, "user", "💻", "acp-chat.sh", ["bash 4+ · coproc", "printf to write, read to read"])
d.box(60, 430, 220, 100, "hook", "🔧", "jq", ["builds and parses", "every message"], title_size=15)
d.box(820, 190, 300, 160, "agent", "🤖", "mm -acp", ["Mini Me in ACP mode", "AGENT_CONFIG=agent.yaml"])
d.chip(870, 450, 200, 50, "mm-acp.stderr.log")
d.edge([(300, 240), (820, 240)], "fd IN → stdin", "requests, and answers to mm's requests", at=(560, 240))
d.edge([(820, 300), (300, 300)], "stdout → fd OUT", "responses, session/update, mm's requests", at=(560, 300))
d.edge([(170, 350), (170, 430)], both=True, dashed=True, color="#78909C")
d.edge([(970, 350), (970, 450)], "stderr", at=(970, 400), lw=70, dashed=True, color="#78909C")
d.write(OUT)

# ─── 6. The bash client: the wait_response loop ───────────────────────────────
d = Diagram("acp-bash-loop", "acp-chat.sh: the wait_response loop",
            "after each request, read lines until the response that carries our id, and handle everything else on the way", height=680)
d.chip(450, 95, 300, 50, "read one line (read -r -t)", role="user")
d.box(450, 195, 300, 120, "decider", "🔀", "Which kind of line?", ["mm numbers its requests from 1 too:", "test for method first"], title_size=15)
d.box(40, 400, 330, 130, "hook", "🛡️", "A request from mm", ["it has method AND id", "answer it with the same id", "(permission, or error -32601)"], title_size=15)
d.box(435, 400, 330, 130, "agent", "💬", "session/update", ["a notification: method, no id", "print the text and tool status"], title_size=15)
d.box(830, 400, 330, 130, "user", "✅", "Our response", ["no method, id == the id we sent", "return its result (or its error)"], title_size=15)
d.chip(895, 590, 200, 46, "done: stopReason", role="agent")
d.edge([(600, 145), (600, 195)])
d.edge([(450, 255), (205, 255), (205, 400)], "1", at=(300, 255), lw=30)
d.edge([(600, 315), (600, 400)], "2", at=(600, 355), lw=30)
d.edge([(750, 255), (995, 255), (995, 400)], "3", at=(900, 255), lw=30)
d.line([(600, 530), (600, 580), (205, 580)], color="#37474F", width=2.2, dashed=False)
d.edge([(205, 530), (205, 580), (25, 580), (25, 120), (450, 120)], "next line", at=(220, 120))
d.edge([(995, 530), (995, 590)])
d.write(OUT)
