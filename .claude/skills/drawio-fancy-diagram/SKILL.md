---
name: drawio-fancy-diagram
description: Create an architecture/flow diagram as an editable draw.io (.drawio) source, plus matching SVG and PNG exports, in a consistent "fancy but simple" visual style (gradients, soft shadows, rounded boxes, dashed grouping containers, a recommended/highlighted path).
keywords: drawio, draw.io, diagram, diagramme, architecture diagram, schema, schéma, mxfile, svg, png, export, flow diagram, archi
---

# Fancy draw.io diagram (+ SVG/PNG export)

## When to use this

The user wants a diagram for a blog post, README or doc that:
- shows a small number of components and how they talk to each other (a linear or lightly-branching flow, not a huge architecture),
- should look polished ("fancy") but stay readable at a glance ("simple"),
- needs to be delivered both as an **editable draw.io source** (`.drawio`) and as **rendered images** (`.svg` + `.png`) to embed in the article.

Keep it simple: 3-6 boxes, one or two edges with short labels, at most one dashed "grouping / alternatives" container. If the user's request needs more than that, push back and suggest splitting into two diagrams rather than cramming everything in.

## Important constraint: no draw.io renderer in the sandbox

There is normally no draw.io CLI / Electron app available here, so the `.drawio` file **cannot be rendered automatically**. The workaround used by this skill — and that you must use too — is:

1. Author the **`.drawio`** file by hand (valid `mxfile`/`mxGraphModel` XML). This is the source of truth the user can open and edit in app.diagrams.net or the desktop app.
2. **Separately hand-author a plain SVG** that visually reproduces the same boxes/colors/text/layout, using the style tokens below. Keep the two in sync whenever you edit one.
3. Render the PNG from that SVG with `rsvg-convert` (see Rendering below).
4. Before declaring the diagram, before/after re-checking with the `Read` tool, re-check visually for text/icon overlap — it's the #1 recurring mistake (see Pitfalls).

If a real draw.io CLI is available in a given environment, prefer it for the export and skip step 2-3 — but still hand-author the `.drawio` first either way.

### Preferred: generate both files from one description

`generator/flowgen.py` writes the `.drawio` **and** the `.svg` from the same Python description (boxes, chips, dashed containers, labelled edges, notes), in the style tokens below — so steps 1 and 2 cannot drift apart. Use it for any new diagram that fits its building blocks; hand-author only what it cannot draw.

- The API is in the module's docstring: `Diagram(name, title, subtitle, width=1200, height=680)`, then `box`, `chip`, `container`, `text`, `edge`, `write(folder)`.
- `generator/examples/` holds the descriptions of the eleven decision-demo diagrams of mini-me (`demos/decision-*/<demo>-flow.*`), with three reusable layouts: a decider alone driven by a script, routing before each turn, a hook on a tool call (`decision_demos.py`), the chat + hook + decider flow (`decision_chat.py`, `decision_chat_golang.py`), and the same flows by configuration, without a hook (`decision_config.py`: decisionContext, decisionTool). To change one of those diagrams, edit its description and re-run it (`python3 .claude/skills/drawio-fancy-diagram/generator/examples/decision_demos.py demos`), then re-render the PNG — never edit the generated `.svg` or `.drawio` by hand, or the next run overwrites it.
- Keep each new description next to the others in `generator/examples/`, so the diagram can be regenerated later.

## Style tokens (reuse these, don't invent new ones)

Canvas: `1200` wide, height depends on content (`600`–`800` typical). Background: very light vertical gradient `#FFFFFF` → `#EEF2FA`.

Title: centered, `font-size 24-25`, `font-weight 700`, color `#1A237E`. Subtitle directly below: `font-size 13-14`, italic, color `#546E7A`.

Boxes: `rounded rect`, corner radius ~`16` (big boxes) / `14` (small boxes), **soft drop shadow**, 2px solid stroke, vertical gradient fill. One component type = one color family, used consistently if the same diagram is reused across an article series:

| Role (example)                  | fill → gradient     | stroke    | text         |
|----------------------------------|----------------------|-----------|---------------|
| Client / editor / entrypoint     | `#E3F2FD` → `#BBDEFB` | `#1565C0` | `#0D47A1`     |
| Agent / runtime / docker-ish     | `#E1F5FE` → `#B3E5FC` | `#0277BD` | `#01579B`     |
| Highlighted / recommended node   | `#F3E5F5` → `#E1BEE7` | `#6A1B9A` (3px stroke) | `#4A148C` |
| Secondary engine / runtime detail| `#FFFDE7` → `#FFF9C4` | `#F9A825` | `#F57F17`     |
| Neutral / alternative option     | `#ECEFF1` → `#CFD8DC` | `#455A64` | `#263238`     |

Box text layout: one emoji/icon glyph centered on its own line, then bold title, then 1-2 small regular subtext lines (11-12px). Don't put the icon inline before the title text on the same line — it collides with centered text (see Pitfalls).

Grouping / "choice" container: large **dashed** rounded rect, `stroke #90A4AE` (outer) or `#B0BEC5` (nested), `fill none` or `#FAFAFA`, label top-aligned, italic bold, `#607D8B`/`#78909C`. Use this to show "pick one of these backends" style alternatives, with a small `— or —` divider text between the highlighted option and the alternatives sub-box.

Badge (e.g. "★ recommended"): small solid pill (`rx = height/2`), fill = the highlighted node's stroke color, white bold text, placed overlapping the top-right corner of that node.

Edges: orthogonal, `stroke #37474F`, `width 2-2.5`, arrowhead(s) (both ends for a bidirectional protocol like a request/response RPC, one end otherwise). Label: short bold line + smaller grey detail line, sitting in a small **white background rect** that masks the line passing behind it (size the rect to the text, don't let it overflow into neighboring boxes — see Pitfalls).

Icons: plain emoji (🧩 🤖 🔀 ⚙️ 🐳 🦙 📦 ☁️ 🔌 ...) picked for recognizability, one per box max. `rsvg-convert` in this sandbox renders emoji **monochrome outline** (no color emoji support) — that's fine and still reads as "fancy enough" for a simple diagram; don't chase color emoji rendering.

## Workflow

1. **List the components and edges** the user described. Assign each a role from the palette table above. Decide if there's a "recommended vs alternatives" grouping to show (dashed container pattern) — only if the user actually described alternatives, don't invent one.
2. **Write the `.drawio`** file (`mxfile` → one `diagram` → `mxGraphModel` with `pageWidth="1200"`). Use `rounded=1;arcSize=14;whiteSpace=wrap;html=1;fillColor=...;strokeColor=...;gradientColor=...;shadow=1;fontSize=14;fontStyle=1;fontColor=...;` for boxes, `dashed=1` variants for containers, `edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor=#37474F;strokeWidth=2;endArrow=block;endFill=1;` for edges. `template.drawio` in this skill folder is a ready-to-copy 3-node example (source → process → recommended/alternatives container) — duplicate and edit its `mxCell`s rather than starting from a blank file.
3. **Write the matching `.svg`** by hand, reusing `template.svg` in this skill folder as a starting point (it already has the `<defs>` for the 5 gradients, the drop-shadow filter and the arrow marker). Lay out boxes at the same coordinates you used in the `.drawio` so both stay visually identical.
4. **Check dependencies, then render the PNG**:
   ```bash
   command -v rsvg-convert >/dev/null || sudo apt-get install -y librsvg2-bin
   fc-list | grep -qi "noto color emoji" || sudo apt-get install -y fonts-noto-color-emoji
   rsvg-convert -w <canvas-width> -h <canvas-height> -o diagram.png diagram.svg
   ```
5. **Validate both XML files parse**:
   ```bash
   python3 -c "import xml.etree.ElementTree as ET; ET.parse('diagram.drawio'); ET.parse('diagram.svg'); print('OK')"
   ```
6. **Read the rendered PNG back** with the `Read` tool and actually look at it before handing it off. Check specifically for the pitfalls below.
7. Deliver `.drawio` + `.svg` + `.png` next to each other (same basename), e.g. in the post's `assets/` folder, and reference the `.svg` (or `.png`) from the article.

## Pitfalls (seen in practice, check for these every time)

- **Emoji without a glyph**: install `fonts-noto-color-emoji` first (without it 🧑 🤖 🚦 render as boxes). Even with it, `rsvg-convert` here draws nothing (or a stray mark) for 🪝 📨 🧭 📄 🗂️ 📜 🎯 📝 ✋ 🐚 🧹. Known to render: 🔍 ⚙️ 🔀 🧰 🛡️ 📋 💬 📥 🧪 🚦 ✅ 🛑 ⚖️ 🤖 🧑 💻 🔧 🗳️. Test a new one by rendering a one-line SVG before using it.
- **Monospace text loses repeated spaces** in SVG: separate columns with ` · ` instead of padding.

- **Icon/text collision**: an emoji placed to the left of a horizontally-centered text line on the *same* line will overlap the text once the string is long enough. Always stack icon above text (own line) inside boxes, centered.
- **Edge label rect too wide for its segment**: a white label-background rect must fit within the line segment between the two boxes it sits on, or it visually bleeds into box borders / the next container. Measure the segment length first, then size the rect (and shorten the label text) to fit with a few px margin.
- **Container label vs first child box**: leave enough vertical gap (~20-25px) between a dashed container's top label and the first box inside it.
- **Multi-file sync drift**: every edit to the `.svg` layout/text must be mirrored in the `.drawio` (and vice versa) — they are two independent hand-written files describing the same picture, nothing keeps them in sync automatically.
- **Don't overcrowd**: if you're reaching for a 3rd color family or a 2nd dashed container, stop and ask whether this should be two diagrams instead. The whole point of this style is that it stays skimmable.

## In this project (Sidekicks, the Rust port)

- The **crate diagram** lives in `docs/diagrams/crates.drawio` (+ `.svg` and `.png`): one box per crate of the workspace (`sidekicks-events`, `-config`, `-acp`, `-agents`, `-store`, `-channels`, `-workspace`, `-lifecycle`, `-creator`, `-sbxcreate`, `-app`, `-ui`, and the `sidekicks` binary), arrows pointing **downwards only**, the `zgui` crates and the ACP library as third-party boxes, the domain crates visibly not depending on zgui. Update it in the same change as any crate that is added, removed or re-wired.
- Generate it from a description with `generator/flowgen.py`, as the existing examples do — add `generator/examples/sidekicks_crates.py` rather than editing the `.drawio` by hand — then export the PNG.
- The old `sidekicks_packages.py` example of the Go project is not carried over: it describes Go packages.
