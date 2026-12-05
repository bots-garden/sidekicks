"""Generates a .drawio and a matching .svg from one description, in the
drawio-fancy-diagram style, so the two files never drift apart.

Usage (see examples/ for complete diagrams):

    import sys; sys.path.insert(0, "<this folder>")
    from flowgen import Diagram

    d = Diagram("my-flow", "Title", "italic subtitle", height=640)  # 1200 wide
    d.box(40, 140, 190, 120, "user", "🧑", "User", ["line 1", "line 2"])
    d.box(330, 360, 250, 140, "decider", "⚖️", "Decider", ["…"], badge="★ decides")
    d.container(650, 340, 510, 180, "dashed group label")
    d.chip(680, 380, 140, 50, "a chip")                # small grey box, bold text
    d.text(600, 590, "a note", 12.5, italic=True)      # also mono=True, bold=True
    d.edge([(230, 200), (330, 200)], "label", "grey sub-label", at=(280, 200))
    d.edge([(455, 260), (455, 360)], both=True)        # arrows at both ends
    d.edge([(580, 430), (650, 430)], dashed=True)    # also color="#78909C" / "#EF6C00"
    d.line([(100, 200), (100, 600)])                 # no arrowhead: lifeline, separator
    d.write("out/dir")    # writes out/dir/my-flow.svg and out/dir/my-flow.drawio

Roles (the palette of SKILL.md): user, agent, decider (3px stroke, the
highlighted node), hook, data. Edges are polylines through the given points;
a label sits in a white rectangle centred on `at` (width from the text, or
`lw`). Then render: rsvg-convert -w 1200 -h <height> -o my-flow.png my-flow.svg
"""

from xml.sax.saxutils import escape

ROLES = {
    "user": ("#E3F2FD", "#BBDEFB", "#1565C0", "#0D47A1", "gBlue", 2),
    "agent": ("#E1F5FE", "#B3E5FC", "#0277BD", "#01579B", "gBlue2", 2),
    "decider": ("#F3E5F5", "#E1BEE7", "#6A1B9A", "#4A148C", "gPurple", 3),
    "hook": ("#FFFDE7", "#FFF9C4", "#F9A825", "#E65100", "gYellow", 2),
    "data": ("#ECEFF1", "#CFD8DC", "#455A64", "#263238", "gGrey", 2),
}

DEFS = """  <defs>
    <linearGradient id="gBg" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#FFFFFF"/><stop offset="100%" stop-color="#EEF2FA"/></linearGradient>
    <linearGradient id="gBlue" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#E3F2FD"/><stop offset="100%" stop-color="#BBDEFB"/></linearGradient>
    <linearGradient id="gBlue2" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#E1F5FE"/><stop offset="100%" stop-color="#B3E5FC"/></linearGradient>
    <linearGradient id="gPurple" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#F3E5F5"/><stop offset="100%" stop-color="#E1BEE7"/></linearGradient>
    <linearGradient id="gYellow" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#FFFDE7"/><stop offset="100%" stop-color="#FFF9C4"/></linearGradient>
    <linearGradient id="gGrey" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#ECEFF1"/><stop offset="100%" stop-color="#CFD8DC"/></linearGradient>
    <filter id="shadow" x="-30%" y="-30%" width="160%" height="160%"><feDropShadow dx="2" dy="3" stdDeviation="4" flood-color="#000000" flood-opacity="0.25"/></filter>
    <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="#37474F"/></marker>
    <marker id="arrowGrey" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="#78909C"/></marker>
    <marker id="arrowOrange" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="#EF6C00"/></marker>
  </defs>"""


def a(s):
    """Escapes a string for an XML attribute."""
    return escape(s, {'"': "&quot;"})


class Diagram:
    def __init__(self, name, title, subtitle, width=1200, height=680):
        self.name, self.title, self.subtitle = name, title, subtitle
        self.w, self.h = width, height
        self.svg = []
        self.cells = []
        self.n = 0

    def _id(self):
        self.n += 1
        return f"c{self.n}"

    def _cell(self, value, style, x, y, w, h, edge=False, points=None):
        cid = self._id()
        if edge:
            (sx, sy), (tx, ty) = points[0], points[-1]
            mids = "".join(f'<mxPoint x="{px}" y="{py}"/>' for px, py in points[1:-1])
            arr = f'<Array as="points">{mids}</Array>' if mids else ""
            self.cells.append(
                f'<mxCell id="{cid}" value="" style="{a(style)}" edge="1" parent="1"><mxGeometry relative="1" as="geometry">'
                f'<mxPoint x="{sx}" y="{sy}" as="sourcePoint"/><mxPoint x="{tx}" y="{ty}" as="targetPoint"/>{arr}</mxGeometry></mxCell>')
        else:
            self.cells.append(
                f'<mxCell id="{cid}" value="{a(value)}" style="{a(style)}" vertex="1" parent="1">'
                f'<mxGeometry x="{x}" y="{y}" width="{w}" height="{h}" as="geometry"/></mxCell>')

    def box(self, x, y, w, h, role, icon, title, lines=(), badge=None, title_size=16):
        f1, f2, stroke, text, grad, sw = ROLES[role]
        self.svg.append(f'  <g filter="url(#shadow)"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="16" fill="url(#{grad})" stroke="{stroke}" stroke-width="{sw}"/></g>')
        block = (28 if icon else 0) + 22 + 17 * len(lines)
        top = y + (h - block) / 2
        cx = x + w / 2
        if icon:
            self.svg.append(f'  <text x="{cx}" y="{top + 22}" text-anchor="middle" font-size="22">{escape(icon)}</text>')
            top += 28
        self.svg.append(f'  <text x="{cx}" y="{top + 17}" text-anchor="middle" font-size="{title_size}" font-weight="700" fill="{text}">{escape(title)}</text>')
        top += 22
        for i, line in enumerate(lines):
            self.svg.append(f'  <text x="{cx}" y="{top + 13 + 17 * i}" text-anchor="middle" font-size="11.5" fill="{text}">{escape(line)}</text>')
        html = (f"{escape(icon)}<br>" if icon else "") + f'<b style="font-size:{title_size}px">{escape(title)}</b>'
        if lines:
            html += '<br><span style="font-size:11.5px;font-weight:normal">' + "<br>".join(escape(l) for l in lines) + "</span>"
        self._cell(html, f"rounded=1;arcSize=14;whiteSpace=wrap;html=1;fillColor={f1};gradientColor={f2};strokeColor={stroke};strokeWidth={sw};shadow=1;fontSize=20;fontColor={text};", x, y, w, h)
        if badge:
            bw = 14 + 7.2 * len(badge)
            bx, by = x + w - bw + 10, y - 12
            self.svg.append(f'  <rect x="{bx}" y="{by}" width="{bw}" height="24" rx="12" fill="{stroke}"/>')
            self.svg.append(f'  <text x="{bx + bw / 2}" y="{by + 16}" text-anchor="middle" font-size="11.5" font-weight="700" fill="#FFFFFF">{escape(badge)}</text>')
            self._cell(f"<b>{escape(badge)}</b>", f"rounded=1;arcSize=50;html=1;fillColor={stroke};strokeColor=none;fontColor=#FFFFFF;fontSize=11;", bx, by, bw, 24)

    def chip(self, x, y, w, h, text, role="data", size=13):
        f1, f2, stroke, color, grad, _ = ROLES[role]
        self.svg.append(f'  <g filter="url(#shadow)"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="url(#{grad})" stroke="{stroke}" stroke-width="2"/></g>')
        self.svg.append(f'  <text x="{x + w / 2}" y="{y + h / 2 + 5}" text-anchor="middle" font-size="{size}" font-weight="700" fill="{color}">{escape(text)}</text>')
        self._cell(f"<b>{escape(text)}</b>", f"rounded=1;arcSize=20;whiteSpace=wrap;html=1;fillColor={f1};gradientColor={f2};strokeColor={stroke};strokeWidth=2;shadow=1;fontSize={size};fontColor={color};", x, y, w, h)

    def container(self, x, y, w, h, label):
        self.svg.append(f'  <rect x="{x}" y="{y}" width="{w}" height="{h}" rx="10" fill="#FAFAFA" fill-opacity="0.7" stroke="#90A4AE" stroke-width="2" stroke-dasharray="7,5"/>')
        self.svg.append(f'  <text x="{x + w / 2}" y="{y + 22}" text-anchor="middle" font-size="13" font-style="italic" font-weight="700" fill="#607D8B">{escape(label)}</text>')
        self._cell(f"<i><b>{escape(label)}</b></i>", "rounded=1;arcSize=3;html=1;dashed=1;dashPattern=7 5;fillColor=#FAFAFA;strokeColor=#90A4AE;strokeWidth=2;verticalAlign=top;fontColor=#607D8B;fontSize=13;", x, y, w, h)

    def text(self, x, y, s, size=12, color="#455A64", italic=False, bold=False, anchor="middle", mono=False):
        st = (' font-style="italic"' if italic else "") + (' font-weight="700"' if bold else "") + (' font-family="DejaVu Sans Mono, monospace"' if mono else "")
        self.svg.append(f'  <text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" fill="{color}"{st}>{escape(s)}</text>')
        w = max(40, len(s) * size * 0.62)
        bx = x - w / 2 if anchor == "middle" else (x if anchor == "start" else x - w)
        style = f"text;html=1;align={'center' if anchor == 'middle' else ('left' if anchor == 'start' else 'right')};verticalAlign=middle;strokeColor=none;fillColor=none;fontSize={size};fontColor={color};fontStyle={(1 if bold else 0) + (2 if italic else 0)};" + ("fontFamily=DejaVu Sans Mono;" if mono else "")
        self._cell(escape(s), style, bx, y - size, w, size + 6)

    def line(self, points, color="#B0BEC5", width=1.5, dashed=True):
        """A plain polyline without arrowheads (a lifeline, a separator)."""
        d = "M" + " L".join(f"{px},{py}" for px, py in points)
        dash = ' stroke-dasharray="6,4"' if dashed else ""
        self.svg.append(f'  <path d="{d}" fill="none" stroke="{color}" stroke-width="{width}"{dash}/>')
        style = f"edgeStyle=none;rounded=0;html=1;strokeColor={color};strokeWidth={width};endArrow=none;startArrow=none;" + ("dashed=1;" if dashed else "")
        self._cell("", style, 0, 0, 0, 0, edge=True, points=points)

    def edge(self, points, label=None, sub=None, at=None, both=False, dashed=False, lw=None, color="#37474F"):
        """color: #37474F (default), #78909C or #EF6C00 — the colours with an arrowhead marker."""
        marker = {"#37474F": "arrow", "#78909C": "arrowGrey", "#EF6C00": "arrowOrange"}[color]
        d = "M" + " L".join(f"{px},{py}" for px, py in points)
        dash = ' stroke-dasharray="6,4"' if dashed else ""
        start = f' marker-start="url(#{marker})"' if both else ""
        self.svg.append(f'  <path d="{d}" fill="none" stroke="{color}" stroke-width="2.2"{dash}{start} marker-end="url(#{marker})"/>')
        style = f"edgeStyle=none;rounded=0;html=1;strokeColor={color};strokeWidth=2;endArrow=block;endFill=1;" + ("startArrow=block;startFill=1;" if both else "startArrow=none;") + ("dashed=1;" if dashed else "")
        self._cell("", style, 0, 0, 0, 0, edge=True, points=points)
        if label:
            lx, ly = at
            width = lw or max(len(label) * 7.6, len(sub or "") * 6.3) + 20
            height = 40 if sub else 24
            self.svg.append(f'  <rect x="{lx - width / 2}" y="{ly - height / 2}" width="{width}" height="{height}" rx="5" fill="#FFFFFF"/>')
            if sub:
                self.svg.append(f'  <text x="{lx}" y="{ly - 3}" text-anchor="middle" font-size="12.5" font-weight="700" fill="#263238">{escape(label)}</text>')
                self.svg.append(f'  <text x="{lx}" y="{ly + 13}" text-anchor="middle" font-size="10.5" fill="#78909C">{escape(sub)}</text>')
            else:
                self.svg.append(f'  <text x="{lx}" y="{ly + 4.5}" text-anchor="middle" font-size="12.5" font-weight="700" fill="#263238">{escape(label)}</text>')
            html = f'<b style="font-size:12.5px;color:#263238">{escape(label)}</b>' + (f'<br><span style="font-size:10.5px;color:#78909C">{escape(sub)}</span>' if sub else "")
            self._cell(html, "text;html=1;align=center;verticalAlign=middle;fillColor=#FFFFFF;strokeColor=none;rounded=1;", lx - width / 2, ly - height / 2, width, height)

    def write(self, folder):
        svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.w}" height="{self.h}" viewBox="0 0 {self.w} {self.h}" font-family="DejaVu Sans, Verdana, sans-serif">', DEFS,
               f'  <rect x="0" y="0" width="{self.w}" height="{self.h}" fill="url(#gBg)"/>',
               f'  <text x="{self.w / 2}" y="38" text-anchor="middle" font-size="25" font-weight="700" fill="#1A237E">{escape(self.title)}</text>',
               f'  <text x="{self.w / 2}" y="61" text-anchor="middle" font-size="14" font-style="italic" fill="#546E7A">{escape(self.subtitle)}</text>']
        # Edges first in the SVG so boxes and labels sit on top of them.
        edges = [s for s in self.svg if s.startswith("  <path")]
        rest = [s for s in self.svg if not s.startswith("  <path")]
        svg += edges + rest + ["</svg>"]
        with open(f"{folder}/{self.name}.svg", "w") as fh:
            fh.write("\n".join(svg) + "\n")
        title = (f'<b style="font-size:25px;color:#1A237E">{escape(self.title)}</b><br>'
                 f'<i style="font-size:14px;color:#546E7A">{escape(self.subtitle)}</i>')
        head = (f'<mxfile host="app.diagrams.net">\n  <diagram id="{self.name}" name="{a(self.title)}">\n'
                f'    <mxGraphModel dx="{self.w}" dy="{self.h}" grid="1" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="{self.w}" pageHeight="{self.h}" background="#F5F7FC" math="0" shadow="0">\n'
                '      <root>\n        <mxCell id="0"/>\n        <mxCell id="1" parent="0"/>\n'
                f'        <mxCell id="title" value="{a(title)}" style="text;html=1;align=center;verticalAlign=middle;strokeColor=none;fillColor=none;" vertex="1" parent="1"><mxGeometry x="{self.w / 2 - 450}" y="12" width="900" height="56" as="geometry"/></mxCell>\n')
        # Edges first here too: draw.io paints in document order.
        cells = [c for c in self.cells if 'edge="1"' in c] + [c for c in self.cells if 'edge="1"' not in c]
        body = "".join(f"        {c}\n" for c in cells)
        with open(f"{folder}/{self.name}.drawio", "w") as fh:
            fh.write(head + body + "      </root>\n    </mxGraphModel>\n  </diagram>\n</mxfile>\n")
