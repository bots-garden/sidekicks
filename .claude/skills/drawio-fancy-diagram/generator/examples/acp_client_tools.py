"""The two diagrams of blog/20261113-mm-acp-client-tools.fr.md (ACP client tools, ticket 202):
20261113-acp-client-tools-overview (who lends what to whom) and
20261113-acp-client-tools-sequence (discovery in both modes, then one call).

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/acp_client_tools.py blog/assets
    rsvg-convert -w 1200 -h 600 -o blog/assets/20261113-acp-client-tools-overview.png blog/assets/20261113-acp-client-tools-overview.svg
    rsvg-convert -w 1200 -h 1260 -o blog/assets/20261113-acp-client-tools-sequence.png blog/assets/20261113-acp-client-tools-sequence.svg
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "blog/assets"

# ─── 1. Overview: the client lends a function to the agent ────────────────────
d = Diagram("20261113-acp-client-tools-overview", "ACP client tools: the client lends its functions to the agent",
            "the model calls client_host_info like bash or read_file; mm forwards the call to the client", height=600)
d.container(40, 110, 320, 400, "ACP client · client.js (Node.js)")
d.box(70, 160, 260, 130, "user", "💻", "ACP client", ["launches mm -acp", "asks the question, shows the answer"])
d.box(70, 340, 260, 130, "decider", "🔧", "host_info()", ["a plain JavaScript function", "os · cpu · memory · uptime"], badge="★ lent tool")
d.edge([(200, 290), (200, 340)], dashed=True, color="#78909C")
d.box(520, 200, 250, 230, "agent", "🤖", "mini-me", ["mm -acp · no bash, no file tools", "tool seen by the model:", "client_host_info"])
d.box(900, 230, 260, 170, "data", "💬", "Model", ["Kronk · Qwen3.5-2B", "OpenAI-compatible API"])
d.edge([(330, 225), (520, 225)], "initialize", "_meta: tools", at=(425, 225))
d.edge([(520, 405), (330, 405)], "host_info call", "_demo.minime/host_info", at=(425, 405), both=True)
d.edge([(770, 315), (900, 315)], "tool call", at=(835, 315), lw=90, both=True)
d.text(600, 548, "No MCP server, no second process: the tool lives in the client, at the end of the pipe it already shares with mm.", 12.5, "#455A64", italic=True)
d.write(OUT)

# ─── 2. Sequence: discovery (meta / request), then a call ─────────────────────
H = 1260
d = Diagram("20261113-acp-client-tools-sequence", "Client tools, from discovery to the answer",
            "two ways to announce the tools, then one call forwarded by mm to the client", height=H)
C, A, M = 230, 700, 1040
d.box(120, 90, 220, 96, "user", "💻", "ACP client", ["client.js"])
d.box(580, 90, 240, 96, "agent", "🤖", "mini-me", ["mm -acp"])
d.box(930, 90, 220, 96, "data", "💬", "Model", ["Kronk"])
for x in (C, A, M):
    d.line([(x, 186), (x, H - 80)])

REQ, RESP, NOTIF = "req", "resp", "notif"
STYLE = {REQ: dict(color="#37474F"), RESP: dict(color="#78909C", dashed=True), NOTIF: dict(color="#EF6C00", dashed=True)}


def msg(y, src, dst, label, kind=REQ):
    d.edge([(src, y), (dst, y)], label, at=((src + dst) / 2, y - 13), **STYLE[kind])


def phase(y, label):
    d.line([(40, y), (1160, y)], color="#90A4AE", width=1.2)
    d.chip(600 - 170, y - 16, 340, 32, label, size=13)


STEP = 42
y = 222
phase(y, "1a · discovery: meta (default)")
for src, dst, label, kind in [
    (C, A, "initialize {_meta: {org.mini-me/tools: [host_info]}}", REQ),
    (A, C, "{agentCapabilities}", RESP),
    (C, A, "session/new {cwd}", REQ),
    (A, C, "{sessionId}", RESP),
]:
    y += STEP
    msg(y, src, dst, label, kind)

y += 52
phase(y, "1b · discovery: request")
for src, dst, label, kind in [
    (C, A, "initialize {_meta: {org.mini-me/tools: true}}", REQ),
    (A, C, "{agentCapabilities}", RESP),
    (C, A, "session/new {cwd}", REQ),
    (A, C, "_org.mini-me/tools/list {sessionId}", REQ),
    (C, A, "{tools: [host_info]}", RESP),
    (A, C, "{sessionId}", RESP),
]:
    y += STEP
    msg(y, src, dst, label, kind)

y += 52
phase(y, "2 · a question, a lent tool")
for src, dst, label, kind in [
    (C, A, "session/prompt \"What OS does my machine run?\"", REQ),
    (A, M, "chat + tools [client_host_info]", REQ),
    (M, A, "tool call client_host_info {topic: os}", RESP),
    (A, C, "session/update tool_call \"client: host_info\"", NOTIF),
    (A, C, "_demo.minime/host_info {topic: os, _meta: {sessionId}}", REQ),
    (C, A, "{content: [{type: text, text: \"Linux 7.0.14 …\"}]}", RESP),
    (A, M, "tool result", REQ),
    (M, A, "\"Your machine runs Linux…\"", RESP),
    (A, C, "session/update agent_message_chunk…", NOTIF),
    (A, C, "{stopReason: end_turn}", RESP),
]:
    y += STEP
    msg(y, src, dst, label, kind)

ly = H - 40
for x, kind, label in [(250, REQ, "request (waits for a response)"), (560, RESP, "response"), (790, NOTIF, "notification (no response)")]:
    d.edge([(x, ly), (x + 50, ly)], **STYLE[kind])
    d.text(x + 60, ly + 4.5, label, 12.5, "#455A64", anchor="start")
d.write(OUT)
