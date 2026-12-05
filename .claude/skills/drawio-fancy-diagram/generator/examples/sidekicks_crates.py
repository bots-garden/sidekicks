"""The crate diagram of Sidekicks (issue #23): docs/diagrams/crates.drawio and .svg.

    python3 .claude/skills/drawio-fancy-diagram/generator/examples/sidekicks_crates.py docs/diagrams
    rsvg-convert -w 1260 -h 1170 -o docs/diagrams/crates.png docs/diagrams/crates.svg

Keep it in sync with LAYERS in crates/sidekicks-testkit/tests/layering.rs. The edges between the
domain crates are written in each box ("uses: …") rather than drawn: drawn, the seventeen edges
cross the rows and the picture stops being readable.
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from flowgen import Diagram

OUT = sys.argv[1] if len(sys.argv) > 1 else "docs/diagrams"

W, H = 250, 104
COLUMNS = [40, 330, 620, 910]
ROWS = {6: 100, 5: 240, 4: 380, 3: 560, 2: 700, 1: 840, 0: 980}


def crate(d, layer, column, role, icon, name, lines):
    d.box(COLUMNS[column], ROWS[layer], W, H, role, icon, name, lines, title_size=14.5)


def main():
    d = Diagram("crates", "Sidekicks — the crates of the workspace",
                "a crate depends only on crates of a lower layer · checked by the layering test",
                width=1260, height=1170)

    for layer, y in ROWS.items():
        d.text(1220, y + H / 2 + 5, f"layer {layer}", 12, "#78909C", bold=True)

    # Interface side.
    crate(d, 6, 1, "user", "💻", "sidekicks (binary)", ["runtime, window, saved layout", "uses: app · ui · config"])
    crate(d, 5, 1, "user", "🧑", "sidekicks-ui", ["the zgui views"])
    crate(d, 4, 1, "hook", "⚙️", "sidekicks-app", ["services the interface calls", "errors → messages for people"])
    d.chip(660, 125, 200, 50, "tokio runtime")
    d.chip(660, 265, 200, 50, "zgui")
    d.edge([(580, 150), (660, 150)], dashed=True, color="#78909C")
    d.edge([(580, 290), (660, 290)], dashed=True, color="#78909C")
    d.edge([(580, 190), (620, 190), (620, 275), (660, 275)], dashed=True, color="#78909C")
    d.text(760, 340, "third-party, interface only (ADR 0002, 0006)", 11.5, "#78909C", italic=True)
    d.edge([(455, 204), (455, 240)])
    d.edge([(330, 150), (300, 150), (300, 430), (330, 430)])
    d.edge([(455, 344), (455, 380)])

    # Domain side.
    d.container(20, 520, 1160, 590, "domain crates — tested without a window, never depend on zgui")
    d.edge([(455, 484), (455, 520)], "calls the domain crates", at=(600, 502), lw=180)
    crate(d, 3, 0, "agent", "🛡️", "sidekicks-sbxcreate", ["writes an sbxenv.yaml", "uses: lifecycle"])
    crate(d, 2, 0, "agent", "🚦", "sidekicks-lifecycle", ["sbx env create / rm", "uses: config · workspace"])
    crate(d, 2, 2, "agent", "🔀", "sidekicks-channels", ["routing, sessions, queue", "uses: acp · agents · config · events · store"])
    crate(d, 1, 0, "agent", "🧰", "sidekicks-workspace", ["agent folder, terminals", "uses: config · events"])
    crate(d, 1, 1, "agent", "🤖", "sidekicks-agents", ["processes, states, logs", "uses: acp · config · events"])
    crate(d, 1, 2, "agent", "🔧", "sidekicks-creator", ["agent creation assistant", "uses: acp"])
    crate(d, 1, 3, "data", "🧪", "sidekicks-testkit", ["fakes, fixtures · dev only", "uses: acp · config · events"])
    crate(d, 0, 0, "agent", "📥", "sidekicks-events", ["the event bus", "uses: nothing"])
    crate(d, 0, 1, "agent", "📋", "sidekicks-config", ["YAML: load, validate, save", "uses: nothing"])
    crate(d, 0, 2, "agent", "💬", "sidekicks-acp", ["ACP client over stdio", "wraps agent-client-protocol"])
    crate(d, 0, 3, "agent", "🗳️", "sidekicks-store", ["channels, messages", "wraps redb"])
    d.text(630, 1140, "sidekicks-app uses every domain crate · sidekicks-ui uses sidekicks-app only · sidekicks-testkit is a dev-dependency of the others", 12, italic=True)
    d.write(OUT)


main()
