"""The description of blog/backup/assets/acp-sequence.{drawio,svg}: an ACP
session (initialize, a prompt with a permission request, a cancel) as a
sequence diagram — lifelines are dashed lines, messages horizontal edges.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/acp_sequence.py blog/backup/assets
    rsvg-convert -w 1200 -h 1240 -o blog/backup/assets/acp-sequence.png blog/backup/assets/acp-sequence.svg
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "blog/backup/assets"

H = 1240
d = Diagram("acp-sequence", "ACP — a session from end to end",
            "the client launches the agent as a subprocess and talks to it in JSON-RPC over stdin/stdout", height=H)

# Lifelines: x of the user, the client and the agent.
U, C, A = 180, 470, 1000
d.box(90, 90, 180, 96, "data", "🧑", "User")
d.box(370, 90, 200, 96, "user", "💻", "Client (Zed)")
d.box(870, 90, 260, 96, "agent", "🤖", "Agent", ["subprocess"])
for x in (U, C, A):
    d.line([(x, 186), (x, H - 80)])

REQ, RESP, NOTIF = "req", "resp", "notif"
STYLE = {REQ: dict(color="#37474F"), RESP: dict(color="#78909C", dashed=True), NOTIF: dict(color="#EF6C00", dashed=True)}


def msg(y, src, dst, label, kind=REQ):
    d.edge([(src, y), (dst, y)], label, at=((src + dst) / 2, y - 13), **STYLE[kind])


def phase(y, label):
    d.line([(40, y), (1160, y)], color="#90A4AE", width=1.2)
    d.chip((C + A) / 2 - 130, y - 16, 260, 32, label, size=13)


STEP = 42
y = 222
phase(y, "1 · initialization")
for src, dst, label, kind in [
    (C, A, "initialize {protocolVersion, clientCapabilities}", REQ),
    (A, C, "{protocolVersion, agentCapabilities}", RESP),
    (C, A, "session/new {cwd, mcpServers}", REQ),
    (A, C, "{sessionId}", RESP),
    (A, C, "session/update available_commands_update", NOTIF),
]:
    y += STEP + (8 if label.startswith("initialize") else 0)
    msg(y, src, dst, label, kind)

y += 52
phase(y, "2 · a prompt, a permission")
y += 8
for src, dst, label, kind in [
    (U, C, "types a question", REQ),
    (C, A, "session/prompt {sessionId, prompt[]}", REQ),
    (A, C, "session/update agent_message_chunk…", NOTIF),
    (A, C, "session/update tool_call (pending)", NOTIF),
    (A, C, "session/request_permission {toolCall, options}", REQ),
    (C, U, "permission dialog", REQ),
    (U, C, "Allow once", REQ),
    (C, A, "{outcome: selected, optionId}", RESP),
    (A, C, "session/update tool_call_update (completed, diff)", NOTIF),
    (A, C, "session/update agent_message_chunk…", NOTIF),
    (A, C, "{stopReason: end_turn}", RESP),
]:
    y += STEP
    msg(y, src, dst, label, kind)

y += 52
phase(y, "3 · cancellation")
y += 8
for src, dst, label, kind in [
    (U, C, "Esc", REQ),
    (C, A, "session/cancel {sessionId}", NOTIF),
    (A, C, "{stopReason: cancelled}", RESP),
]:
    y += STEP
    msg(y, src, dst, label, kind)

# Legend.
ly = H - 40
for x, kind, label in [(250, REQ, "request (waits for a response)"), (560, RESP, "response"), (790, NOTIF, "notification (no response)")]:
    d.edge([(x, ly), (x + 50, ly)], **STYLE[kind])
    d.text(x + 60, ly + 4.5, label, 12.5, "#455A64", anchor="start")

d.write(OUT)
