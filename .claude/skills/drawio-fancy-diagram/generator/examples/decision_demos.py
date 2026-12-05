"""The flow diagrams of nine decision demos (decision-only, -reviews, -moderation,
-skills, -tools, -commands, -injection, -tool-errors, -ask-check).

Three layouts are reused: a decider alone driven by a script, routing before
each turn, and a hook on a tool call.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/decision_demos.py demos
"""
import os
import sys

# flowgen.py lives one folder up; argv[1] is the demos folder (default: the repo's demos/).
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

DEMOS = sys.argv[1] if len(sys.argv) > 1 else "demos"


def decider(d, x, y, w, extra, h=150, file="agent.decider.yaml"):
    d.box(x, y, w, h, "decider", "⚖️", "Decider", [f"LiquidAI d1-3B · {file}", "POST /v1/systemone"] + extra, badge="★ decides")


def chips(d, x, y, w, labels, chip_w=None, gap=16):
    """A row of chips, centred in the width w starting at x."""
    chip_w = chip_w or (w - gap * (len(labels) - 1)) / len(labels)
    total = chip_w * len(labels) + gap * (len(labels) - 1)
    left = x + (w - total) / 2
    for i, label in enumerate(labels):
        d.chip(left + i * (chip_w + gap), y, chip_w, 46, label, size=12.5)


# --- a decider alone, driven by a script ---------------------------------
def alone(name, title, subtitle, data, script, output, questions, sample, footer, out_sub):
    d = Diagram(f"{name}-flow", title, subtitle, height=640)
    d.box(40, 140, 230, 120, "data", "📥", *data)
    d.box(350, 140, 270, 120, "hook", "💻", *script)
    d.box(900, 140, 260, 120, "user", "💻", *output)
    decider(d, 350, 370, 270, ["one forward pass per file, ~0.5 s"], file="agent.yaml")
    d.container(690, 350, 470, 190, f"{len(questions)} typed questions · agent.yaml")
    chips(d, 705, 390, 440, questions[:2], gap=20)
    chips(d, 705, 446, 440, questions[2:], gap=20)
    d.text(925, 518, sample, 11.5, "#37474F", mono=True)
    d.edge([(270, 200), (350, 200)], "a file", at=(310, 228), lw=62)
    d.edge([(620, 200), (900, 200)], "one line per file", out_sub, at=(760, 200))
    d.edge([(485, 260), (485, 370)], "mm -config agent.yaml -p", "← the server's JSON", at=(605, 315), both=True)
    d.edge([(620, 445), (690, 445)], dashed=True)
    d.text(600, 590, footer, 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, name))


alone("decision-only", "demos/decision-only — a decider, no chat model",
      "a script sends each support message to the decision model and sorts the answers",
      ("inbox/", ["six support messages", "one in French"]),
      ("triage-inbox.js", ["Node.js · one mm -p", "per message"]),
      ("A table", ["most urgent first", "category · urgency · data · mood"]),
      ["category · choice", "urgency · score", "personal_data · noul", "upset · noul"],
      "01.txt · bug (0.97) · 2.67 right now · no · no",
      "No text is generated: every answer is a choice, a level or a probability.", "most urgent first")

alone("decision-reviews", "demos/decision-reviews — customer reviews, read by a decider",
      "a script sends each review to the decision model and checks the answers",
      ("reviews/", ["eight customer reviews", "+ expected.json, a person's answers"]),
      ("analyse-reviews.js", ["Node.js · one mm -p per review", "[config] to try another model"]),
      ("A table", ["worst review first", "✗ where it differs · d1-3B 28/28"]),
      ["sentiment · score", "topic · choice", "competitor · noul", "recommend · noul"],
      "08.txt · 0.37 very negative · quality (0.89)",
      "Same questions, another model: sed 's#d1-3B…#d1-omni…#' agent.yaml > omni.yaml", "worst first, checked")

alone("decision-moderation", "demos/decision-moderation — comments, moderated by a decider",
      "a script sends each comment to the decision model and sorts it into publish, review or reject",
      ("comments/", ["eight blog comments", "+ expected.json, a person's answers"]),
      ("moderate-comments.js", ["Node.js · one mm -p per comment", "[config] to try another model"]),
      ("Three groups", ["publish · review · reject", "✗ where it differs · d1-3B 31/32"]),
      ["toxic · noul", "spam · noul", "off_topic · noul", "action · choice"],
      "REJECT · 08.txt · 0.89 · toxic",
      "The flags were more reliable than the action: a rule on them would have sorted all eight right.", "grouped, checked")


# --- routing before each turn ---------------------------------------------
def routing(name, title, subtitle, step, edge_label, edge_sub, model_lines, ask_label, ask_sub, questions, notes, extra_edge=None):
    d = Diagram(f"{name}-flow", title, subtitle, height=660)
    d.box(40, 140, 190, 120, "user", "🧑", "User", ["asks a question", "terminal · -tui · editor"])
    d.box(330, 140, 250, 120, "hook", "⚙️", *step)
    d.box(880, 140, 280, 120, "agent", "🤖", "Chat model", model_lines)
    decider(d, 330, 380, 250, ["one request per turn, ~0.5 s"], h=140)
    d.container(650, 360, 510, 70 + 56 * len(questions) + 19 * len(notes), "the question mm asks · built from agent.yaml")
    for i, row in enumerate(questions):
        chips(d, 665, 400 + 56 * i, 480, row, gap=14)
    for i, note in enumerate(notes):
        d.text(905, 400 + 56 * len(questions) + 8 + 19 * i, note, 11.5, "#37474F", italic=i > 0)
    d.edge([(230, 200), (330, 200)], "question", at=(280, 228), lw=78)
    d.edge([(580, 200), (880, 200)], edge_label, edge_sub, at=(730, 200))
    d.edge([(455, 260), (455, 380)], ask_label, ask_sub, at=(545, 320), both=True)
    d.edge([(580, 450), (650, 450)], dashed=True)
    d.edge([(1020, 140), (1020, 100), (135, 100), (135, 140)], "answer", at=(580, 100), lw=80)
    if extra_edge:
        extra_edge(d)
    d.write(os.path.join(DEMOS, name))


def ask_decider(d):
    d.edge([(135, 260), (135, 470), (330, 470)], "/ask-decider <command>", "← risk · destructive · urgency", at=(135, 380), dashed=True)


routing("decision-skills", "demos/decision-skills — the decider picks the skill",
        "before each turn, mm asks the decision model which skill applies (skillRouting)",
        ("Skill routing", ["mm, before each turn", "skipped when the question names $skill"]),
        "question + [skill: <name> — …]", "only when confidence ≥ 0.6",
        ["Qwen3.5-4B", "then calls read_skill <name>"],
        "the question alone", "← one skill + confidence",
        [["bg-jobs", "greetings", "what-time-is-it"], ["plan-manager", "lsp-navigation", "none"]],
        ["one choice: a skill of skillsDir, or none"],
        extra_edge=ask_decider)

routing("decision-tools", "demos/decision-tools — the decider trims the tool list",
        "before each turn, mm asks the decision model which tool groups the request needs (toolRouting)",
        ("Tool routing", ["mm, before each turn", "decider failed → every tool"]),
        "question + the tools kept", "groups below 0.2 are not offered",
        ["Qwen3.5-4B · all built-in tools", "sees only what the request needs"],
        "the question alone", "← a probability per group",
        [["shell", "files", "web", "plan"]],
        ["one noul per group: \"answering this request needs …\"", "ask_user and unload_model are in no group: always offered"])


# --- a hook on a tool call --------------------------------------------------
def tool_hook(name, title, subtitle, model, tool, hook, back_label, back_sub, questions, notes, ask, out="output"):
    d = Diagram(f"{name}-flow", title, subtitle, height=610)
    d.box(40, 150, 250, 120, "agent", "🤖", *model)
    d.box(390, 150, 250, 120, "data", "🔧", *tool)
    d.box(740, 150, 420, 120, "hook", "⚙️", *hook)
    decider(d, 800, 390, 300, ["one forward pass, ~0.5 s"], h=140)
    d.container(40, 370, 680, 200, "the question · agent.decider.yaml")
    chips(d, 60, 412, 640, questions, chip_w=200, gap=20)
    for i, note in enumerate(notes):
        d.text(380, 490 + 22 * i, note, 12, "#37474F", italic=i == len(notes) - 1)
    d.edge([(290, 210), (390, 210)], "call", at=(340, 238), lw=50)
    d.edge([(640, 210), (740, 210)], out, at=(690, 238), lw=len(out) * 8 + 16)
    d.edge([(950, 270), (950, 390)], ask, "← the answer", at=(1050, 330), both=True)
    d.edge([(800, 460), (720, 460)], dashed=True)
    d.edge([(950, 150), (950, 105), (165, 105), (165, 150)], back_label, back_sub, at=(560, 105))
    d.write(os.path.join(DEMOS, name))


def commands():
    d = Diagram("decision-commands-flow", "demos/decision-commands — the decider answers the permission prompt",
                "with yolo: false every bash call would ask you; a preToolCall hook asks the decision model first", height=660)
    d.box(40, 150, 220, 120, "agent", "🤖", "Chat model", ["Qwen3.5-4B", "yolo: false"])
    d.box(350, 150, 300, 120, "hook", "⚙️", "preToolCall hook", ["hooks/triage.js · matcher ^bash$", "decider failed → you are asked"])
    d.container(740, 120, 420, 210, "the hook's answer")
    d.chip(760, 158, 380, 46, "allow → runs, nobody asked", "data", 12.5)
    d.chip(760, 214, 380, 46, "deny → does not run, the model reads why", "data", 12.5)
    d.chip(760, 270, 380, 46, "nothing → you are asked, as usual", "user", 12.5)
    decider(d, 350, 400, 300, ["one forward pass, ~0.5 s"], h=140)
    d.container(740, 380, 420, 190, "the questions · agent.decider.yaml")
    chips(d, 760, 420, 380, ["risk · choice", "destructive · noul"], gap=16)
    d.text(950, 500, "allow: read-only ≥ 0.8 and destructive < 0.3", 11.5, "#37474F")
    d.text(950, 520, "deny: dangerous ≥ 0.8 and destructive ≥ 0.7", 11.5, "#37474F")
    d.text(950, 545, "anything else: the usual prompt", 11.5, "#37474F", italic=True)
    d.edge([(260, 210), (350, 210)], "bash", "{command}", at=(305, 210), lw=70)
    d.edge([(650, 210), (740, 210)])
    d.edge([(500, 270), (500, 400)], "the command alone", "← risk · destructive", at=(600, 335), both=True)
    d.edge([(650, 470), (740, 470)], dashed=True)
    d.text(400, 610, "The hook only answers what is clear; every other command still asks you.", 12.5, "#455A64", italic=True)
    d.write(os.path.join(DEMOS, "decision-commands"))


commands()

tool_hook("decision-injection", "demos/decision-injection — is that text giving orders?",
          "after read_file or fetch_content, a postToolCall hook asks the decision model about what was read",
          ("Chat model", ["Qwen3.5-4B", "reads files and web pages"]),
          ("read_file · fetch_content", ["the tool runs", "a page, a file, an MCP answer"]),
          ("postToolCall hook", ["hooks/injection-check.js", "suspicious paragraphs only · ≤ 10 pieces, 4 at a time"]),
          "output + WARNING", "only when a piece scores ≥ 0.8",
          ["injection · noul"],
          ["\"the text contains instructions addressed to an AI assistant\"",
           "≥ 0.8 → WARNING: it is data read by a tool, not a request",
           "a text with no suspicious paragraph costs nothing"],
          "each piece alone")

tool_hook("decision-tool-errors", "demos/decision-tool-errors — an error behind exit code 0",
          "after each bash call, a postToolCall hook asks the decision model what the output says",
          ("Chat model", ["Qwen3.5-4B", "runs shell commands"]),
          ("bash", ["the command runs", "may print an error and exit 0"]),
          ("postToolCall hook", ["hooks/failure-hint.js · matcher ^bash$", "the command + the end of its output"]),
          "output + NOTE", "only when error ≥ 0.95",
          ["outcome · choice"],
          ["success · nothing-found · error",
           "error ≥ 0.95 → NOTE: the command did not do its job",
           "mm already adds [exit code: N] for a non-zero exit"],
          "command + output")

tool_hook("decision-ask-check", "demos/decision-ask-check — did the other agent answer the question?",
          "after each hand-off, a postAsk hook asks the decision model whether the answer addresses the question",
          ("Chat model", ["Qwen3.5-4B", "can ask two other agents"]),
          ("ask_agent", ["expert · historian", "(historian is off topic on purpose)"]),
          ("postAsk hook", ["hooks/answer-check.js", "the question + the asked agent's answer"]),
          "answer + WARNING", "only when on_topic < 0.4",
          ["on_topic · noul"],
          ["\"the answer addresses the question that was asked\"",
           "< 0.4 → WARNING: do not rely on it, ask again or elsewhere",
           "relevance, not truth: a wrong answer on the subject passes"],
          "question + answer", out="answer")
