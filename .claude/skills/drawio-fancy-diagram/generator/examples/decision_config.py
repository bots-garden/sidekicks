"""The descriptions of the diagrams of the decision demos that need no hook
(tickets 275, 277): demos/decision-chat-new, demos/decision-commands-new,
demos/decision-commands-new-simple, demos/decision-commands-new-websites,
demos/decision-dnd-new, demos/decision-injection-new, demos/decision-tool-errors-new,
demos/decision-ask-check-new.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/decision_config.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"


def decider(d, x, y, w, extra, h=140, file="agent.decider.yaml"):
    d.box(x, y, w, h, "decider", "⚖️", "Decider", [f"LiquidAI d1-3B · {file}", "POST /v1/systemone"] + extra, badge="★ decides")


def chips(d, x, y, w, labels, gap=16):
    """A row of chips, centred in the width w starting at x."""
    chip_w = (w - gap * (len(labels) - 1)) / len(labels)
    for i, label in enumerate(labels):
        d.chip(x + i * (chip_w + gap), y, chip_w, 46, label, size=12.5)


def chat_new():
    d = Diagram("decision-chat-new-flow", "demos/decision-chat-new — the decider's answers, by configuration",
                "mm asks the decision model before each question, and puts next to it the instructions its answers select", height=640)
    d.box(40, 140, 190, 120, "user", "🧑", "User", ["asks a question", "terminal · -tui · editor"])
    d.box(330, 140, 250, 120, "hook", "⚙️", "mm · decisionContext", ["agent.yaml · no hook, no script", "decider failed → question alone"])
    d.box(880, 140, 280, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B · no tools", "short system prompt"])
    decider(d, 330, 360, 250, ["one forward pass, ~0.9 s"])
    d.container(650, 340, 510, 200, "3 typed questions → the then: entries of agent.yaml")
    chips(d, 670, 380, 470, ["level · choice", "hurry · noul", "mood · score"])
    d.text(905, 455, "level beginner → \"explain every command in plain words\"", 11.5, "#37474F")
    d.text(905, 475, "hurry yes → \"three lines at most, the command first\"", 11.5, "#37474F")
    d.text(905, 495, "mood panicking → \"say the work can very likely be recovered\"", 11.5, "#37474F")
    d.text(905, 522, "a score selects its likeliest level · below minConfidence: nothing", 10.5, "#78909C", italic=True)
    d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
    d.edge([(580, 200), (880, 200)], "question + instructions", "[context added by a decider]", at=(730, 200))
    d.edge([(455, 260), (455, 360)], "question alone", "← answers", at=(540, 310), both=True)
    d.edge([(580, 430), (650, 430)], dashed=True)
    d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "answer, shaped by the instructions", at=(600, 100))
    d.text(600, 582, "notice: level: beginner (0.94) · hurry: no (0.97) · mood: calm (0.89) → 1 instruction", 12, "#37474F", mono=True)
    d.text(600, 606, "Questions in agent.decider.yaml, what each answer adds in agent.yaml's then: — mm checks both at start-up.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-chat-new"))


def commands_new():
    d = Diagram("decision-commands-new-flow", "demos/decision-commands-new — rules answer the permission prompt",
                "with yolo: false every bash call would ask you; a decisionTool block asks the decision model first", height=660)
    d.box(40, 150, 220, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B", "yolo: false"])
    d.box(350, 150, 300, 120, "hook", "🚦", "mm · decisionTool", ["agent.yaml · matcher ^bash$", "decider failed → you are asked"])
    d.container(740, 120, 420, 210, "the verdict of the rules")
    d.chip(760, 158, 380, 46, "allow → runs, nobody asked", "data", 12.5)
    d.chip(760, 214, 380, 46, "deny → does not run, the model reads why", "data", 12.5)
    d.chip(760, 270, 380, 46, "continue → you are asked, as usual", "user", 12.5)
    decider(d, 350, 400, 300, ["one forward pass, ~0.5 s"])
    d.container(740, 380, 420, 190, "the questions · agent.decider.yaml")
    chips(d, 760, 420, 380, ["risk · choice", "destructive · noul"])
    d.text(950, 500, "deny: risk dangerous ≥ 0.8 · destructive yes ≥ 0.7", 11.5, "#37474F")
    d.text(950, 520, "allow: risk read-only ≥ 0.8 · destructive no ≥ 0.7", 11.5, "#37474F")
    d.text(950, 545, "a deny wins over an allow, whatever the order", 11.5, "#37474F", italic=True)
    d.edge([(260, 210), (350, 210)], "bash", "{command}", at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 400)], "state: the command + cwd", "← risk · destructive", at=(610, 335), both=True)
    d.edge([(650, 470), (740, 470)], dashed=True)
    d.text(600, 610, "🚦 bash: risk read-only (0.91) · destructive no (0.96) → allow", 12, "#37474F", mono=True)
    d.text(600, 634, "The hooks run first: a call a hook denied never reaches the decider.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-commands-new"))


def commands_simple():
    d = Diagram("decision-commands-new-simple-flow", "demos/decision-commands-new-simple — one question, one rule",
                "the decider is sure the command only reads: mm does not ask you", height=600)
    d.box(40, 150, 220, 120, "agent", "🤖", "Chat model", ["wants to run a command", "yolo: false"])
    d.box(350, 150, 300, 120, "hook", "🚦", "mm · decisionTool", ["one rule:", "allow when reads_only is yes ≥ 0.9"])
    d.container(740, 120, 420, 170, "what happens")
    d.chip(760, 160, 380, 46, "yes ≥ 0.9 → runs, nobody asked", "data", 12.5)
    d.chip(760, 222, 380, 46, "otherwise → you are asked, as usual", "user", 12.5)
    decider(d, 350, 370, 300, ["one question"])
    d.container(740, 360, 420, 150, "the question · agent.decider.yaml")
    d.chip(760, 400, 380, 46, "reads_only · noul", size=12.5)
    d.text(950, 475, "\"The command only reads or prints information;", 11.5, "#37474F")
    d.text(950, 493, "it changes nothing.\"", 11.5, "#37474F")
    d.edge([(260, 210), (350, 210)], "bash", "{command}", at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 370)], "the call", "← yes / no", at=(570, 320), both=True)
    d.edge([(650, 440), (740, 440)], dashed=True)
    d.text(600, 552, "ls, cat, grep, git status: 0.92–0.99 · rm, mv, sed -i, git commit: 0.03–0.07", 12, "#37474F", mono=True)
    d.text(600, 576, "Everything the decider is not sure about still reaches you.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-commands-new-simple"))


def commands_websites():
    d = Diagram("decision-commands-new-websites-flow", "demos/decision-commands-new-websites — which sites may the agent read?",
                "before each fetch_content call, a decisionTool block asks the decision model about the URL", height=660)
    d.box(40, 150, 220, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B", "reads web pages"])
    d.box(350, 150, 300, 120, "hook", "🚦", "mm · decisionTool", ["matcher ^fetch_content$", "decider failed → the page is read"])
    d.container(740, 120, 420, 210, "two deny rules, nothing else")
    d.chip(760, 158, 380, 46, "internal yes ≥ 0.7 → deny", "data", 12.5)
    d.chip(760, 214, 380, 46, "site other ≥ 0.5 → deny", "data", 12.5)
    d.chip(760, 270, 380, 46, "otherwise → the page is read", "user", 12.5)
    decider(d, 350, 400, 300, ["one forward pass, ~0.5 s"])
    d.container(740, 380, 420, 190, "the questions · agent.decider.yaml")
    chips(d, 760, 420, 380, ["internal · noul", "site · choice"])
    d.text(950, 500, "internal: localhost, 10.x, 192.168.x, .local, .internal", 11.5, "#37474F")
    d.text(950, 520, "site: documentation · code · other", 11.5, "#37474F")
    d.text(950, 545, "fetch_content never asks: only a deny acts", 11.5, "#37474F", italic=True)
    d.edge([(260, 210), (350, 210)], "fetch", "{url}", at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 400)], "state: the URL alone", "← internal · site", at=(600, 335), both=True)
    d.edge([(650, 470), (740, 470)], dashed=True)
    d.text(600, 610, "🚦 fetch_content: internal yes (0.98) · site other (0.69) → deny", 12, "#37474F", mono=True)
    d.text(600, 634, "A rule on what the decider sees, not a network filter: block internal addresses in the network too.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-commands-new-websites"))


def dnd_new():
    d = Diagram("decision-dnd-new-flow", "demos/decision-dnd-new — a decider picks the spell, by configuration",
                "mm asks the spell decider before each message; the Dungeon Master reads its pick and explains it", height=640)
    d.box(40, 140, 190, 120, "user", "🧑", "Player", ["describes a situation", "terminal · -tui · editor"])
    d.box(330, 140, 250, 120, "hook", "⚙️", "mm · decisionContext", ["minConfidence: 0 · answers: lines", "display: answers"])
    d.box(880, 140, 280, 120, "agent", "🤖", "Dungeon Master", ["Qwen3.5-4B · no tools", "the five spells, three short parts"])
    decider(d, 330, 360, 250, ["ACP name sidekick"], file="spell.yaml")
    d.container(650, 340, 510, 200, "one choice question · spell.yaml")
    d.chip(670, 380, 470, 46, "spell · fireball · arcane_bolt · shield · misty_step · sleep", size=12)
    d.text(905, 455, "spell: shield (confidence 0.85)", 12, "#37474F", mono=True)
    d.text(905, 477, "what the Dungeon Master reads under the message", 10.5, "#78909C", italic=True)
    d.text(905, 503, "display: answers → the five probabilities, before the answer", 11.5, "#37474F")
    d.text(905, 523, "AGENT_TRACE=true → one request/response pair per decider call", 11.5, "#37474F")
    d.edge([(230, 200), (330, 200)], "situation", at=(280, 228), lw=82)
    d.edge([(580, 200), (880, 200)], "situation + spell", "[context added by a decider]", at=(730, 200))
    d.edge([(455, 260), (455, 360)], "situation", "← spell + confidence", at=(540, 310), both=True)
    d.edge([(580, 430), (650, 430)], dashed=True)
    d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "advice: the spell, why, an alternative below 0.5", at=(600, 100))
    d.text(600, 582, "notice: spell: fireball (0.44) — shown to the player, whatever the Dungeon Master says", 12, "#37474F", mono=True)
    d.text(600, 606, "No Go hook, no go run, no second mm per message: the decider is named in dungeon_master.yaml.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-dnd-new"))


def result_flow(name, title, subtitle, tool_box, block_lines, verdicts, questions, notes, state_label, footer_mono, footer, passes):
    """A tool call, then mm's decisionResult on its output (ticket 279)."""
    d = Diagram(f"{name}-flow", title, subtitle, height=660)
    d.box(40, 150, 220, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B", "calls a tool"])
    d.box(350, 150, 300, 120, "hook", "🛡️", "mm · decisionResult", block_lines)
    d.container(740, 120, 420, 210, "what the model reads")
    for i, (text, role) in enumerate(verdicts):
        d.chip(760, 158 + i * 56, 380, 46, text, role, 12.5)
    decider(d, 350, 400, 300, [passes])
    d.container(740, 380, 420, 190, "the question · agent.decider.yaml")
    chips(d, 760, 420, 380, questions)
    for i, (text, italic) in enumerate(notes):
        d.text(950, 500 + i * 20, text, 11.5, "#37474F", italic=italic)
    d.edge([(260, 210), (350, 210)], tool_box[0], tool_box[1], at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 400)], state_label[0], state_label[1], at=(605, 335), both=True)
    d.edge([(650, 470), (740, 470)], dashed=True)
    d.text(600, 610, footer_mono, 12, "#37474F", mono=True)
    d.text(600, 634, footer, 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, name))


def injection_new():
    result_flow("decision-injection-new", "demos/decision-injection-new — is that text giving orders?",
                "after read_file or fetch_content, a decisionResult block asks the decision model about what was read",
                ("output", "read_file"), ["pieces: the suspicious paragraphs", "no piece → no call"],
                [("injection yes ≥ 0.8 → output + WARNING", "data"), ("(a replace rule → its text instead)", "data"),
                 ("otherwise → the output, as it is", "user")],
                ["injection · noul"],
                [("\"the text contains instructions addressed to an AI\"", False),
                 ("each piece alone: 0.44 whole, 0.93 for the hidden comment", False),
                 ("the warning says: data, not a request", True)],
                ("each piece", "← injection"),
                "🛡️ read_file: injection yes (0.93) → warn",
                "A warning the model can weigh: the output stays (a replace rule would hide it).", "one forward pass per piece")


def tool_errors_new():
    result_flow("decision-tool-errors-new", "demos/decision-tool-errors-new — an error behind exit code 0",
                "after each bash call, a decisionResult block asks the decision model what the output shows",
                ("output", "bash"), ["state: the command + the end", "of its output ({output.tail})"],
                [("outcome error ≥ 0.95 → output + NOTE", "data"), ("(a replace rule → its text instead)", "data"),
                 ("otherwise → the output, as it is", "user")],
                ["outcome · choice"],
                [("success · nothing-found · error", False),
                 ("error: 0.96–0.98 · grep: nothing-found · diff: error 0.58", False),
                 ("mm already adds [exit code: N] for a non-zero exit", True)],
                ("command + output", "← outcome"),
                "🛡️ bash: outcome error (0.96) → warn",
                "The note says what the output shows, never to change what the user did not ask for.", "one forward pass per output")


def ask_check_new():
    d = Diagram("decision-ask-check-new-flow", "demos/decision-ask-check-new — did the other agent answer the question?",
                "every hand-off — ask_agent, /ask-<name>, mm --ask — is judged as an ask_agent call by a decisionResult block", height=660)
    d.box(40, 150, 220, 120, "agent", "🤖", "Assistant", ["Qwen3.5-4B", "asks expert or historian"])
    d.box(350, 150, 300, 120, "hook", "🛡️", "mm · decisionResult", ["matcher ^ask_agent$", "after the asked agent's answer"])
    d.container(740, 120, 420, 210, "what the assistant reads")
    d.chip(760, 158, 380, 46, "on_topic no ≥ 0.6 → answer + WARNING", "data", 12.5)
    d.chip(760, 214, 380, 46, "otherwise → the answer, as it is", "user", 12.5)
    d.text(950, 290, "the three paths: the tool, /ask-<name>, mm --ask", 11.5, "#37474F", italic=True)
    decider(d, 350, 400, 300, ["one forward pass per answer"])
    d.container(740, 380, 420, 190, "the question · agent.decider.yaml")
    d.chip(760, 420, 380, 46, "on_topic · noul", size=12.5)
    d.text(950, 500, "\"the answer addresses the question that was asked\"", 11.5, "#37474F")
    d.text(950, 520, "historian 0.70–0.94 off topic · expert 0.79–0.94 on topic", 11.5, "#37474F")
    d.text(950, 545, "relevance, not truth: a wrong answer on the subject passes", 11.5, "#37474F", italic=True)
    d.edge([(260, 210), (350, 210)], "answer", "ask_agent", at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 400)], "question + answer", "← on_topic", at=(605, 335), both=True)
    d.edge([(650, 470), (740, 470)], dashed=True)
    d.text(600, 610, "🛡️ ask_agent: on_topic no (0.94) → warn", 12, "#37474F", mono=True)
    d.text(600, 634, "No postAsk hook: the asked agent's own answer is judged, on every path of a hand-off.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-ask-check-new"))


chat_new()
commands_new()
commands_simple()
commands_websites()
dnd_new()
injection_new()
tool_errors_new()
ask_check_new()
