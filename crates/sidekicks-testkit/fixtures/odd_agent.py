#!/usr/bin/env python3
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
"""A hand-written ACP agent: answers `initialize` with the protocol version given as argv[1].

The agent side of the ACP library normalises the version it answers; this script writes the
JSON-RPC lines itself, so a client can be tested against any version.
"""
import json
import sys

VERSION = int(sys.argv[1])


def answer(message_id, result):
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": message_id, "result": result}) + "\n")
    sys.stdout.flush()


def chunk(text):
    update = {"sessionUpdate": "agent_message_chunk", "content": {"type": "text", "text": text}}
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "s1", "update": update}}) + "\n")


for line in sys.stdin:
    message = json.loads(line)
    method, message_id = message.get("method"), message.get("id")
    if method == "initialize":
        answer(message_id, {"protocolVersion": VERSION, "agentCapabilities": {}, "authMethods": []})
    elif method == "session/new":
        answer(message_id, {"sessionId": "s1"})
    elif method == "session/prompt":
        chunk("odd hello")
        answer(message_id, {"stopReason": "end_turn"})
