"""Draws the charts of README.md (docs/*.svg, light and dark) from the numbers below: python3 scripts/charts.py

The same numbers stand in the README's tables. Change both after measuring again.
"""

import pathlib

# word errors in %: the built-in model, the accurate model
ACCURACY = [
    ("Ovoz chiqarib o‘qish", 10.7, 7.6),
    ("Viloyat shevalari", 10.1, 6.5),
    ("Erkin suhbat", 12.3, 20.5),
    ("Ovozli xabarlar", 19.6, 20.4),
    ("Kafe shovqini", 21.3, 13.6),
    ("Gavjum maydon", 16.7, 11.1),
]
# milliseconds from letting the key go to the final text: 0.1, now
WAIT = [("Qisqa jimlikdan keyin", 178, 26), ("Gap tugashi bilan", 224, 113)]
# how many times faster than the recording plays
SPEED = [
    ("Mac, M2 Pro", 64),
    ("Windows, ARM", 58),
    ("Windows, x64", 27),
    ("Mac, Intel", 17),
]

LIGHT = dict(name="light", surface="#ffffff", ink="#191919", soft="#666666", line="#d9d9d9", one="#257de0", two="#f47230", old="#9c9c9c")
DARK = dict(name="dark", surface="#191919", ink="#efefef", soft="#9c9c9c", line="#3a3a3a", one="#338ced", two="#e76624", old="#666666")
WIDTH, LEFT, RIGHT, BAR = 760, 190, 70, 14


def chart(theme, title, note, rows, series, unit):
    """Horizontal bars: `rows` are (label, number, …) and `series` (name, colour) for each number."""
    most = max(max(r[1:]) for r in rows)
    scale = (WIDTH - LEFT - RIGHT) / most
    group = len(series) * (BAR + 2) + 16
    top = 96 if len(series) > 1 else 72
    height = top + len(rows) * group + 8
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{height}" viewBox="0 0 {WIDTH} {height}" '
        f'role="img" aria-label="{title}" font-family="system-ui, -apple-system, Segoe UI, sans-serif">',
        f'<rect width="{WIDTH}" height="{height}" rx="10" fill="{theme["surface"]}"/>',
        f'<text x="20" y="32" font-size="17" font-weight="600" fill="{theme["ink"]}">{title}</text>',
        f'<text x="20" y="53" font-size="13" fill="{theme["soft"]}">{note}</text>',
    ]
    if len(series) > 1:
        x = LEFT
        for name, colour in series:
            out.append(f'<rect x="{x}" y="69" width="12" height="12" rx="3" fill="{theme[colour]}"/>')
            out.append(f'<text x="{x + 18}" y="80" font-size="13" fill="{theme["ink"]}">{name}</text>')
            x += 44 + 7.4 * len(name)
    for i, (label, *numbers) in enumerate(rows):
        y = top + i * group + 6
        middle = y + (len(series) * (BAR + 2) - 2) / 2
        out.append(f'<text x="{LEFT - 12}" y="{middle + 4.5}" font-size="13" text-anchor="end" fill="{theme["ink"]}">{label}</text>')
        for j, (number, (_, colour)) in enumerate(zip(numbers, series)):
            at, long = y + j * (BAR + 2), max(number * scale, 4)
            # square at the axis, rounded at the end
            out.append(
                f'<path d="M{LEFT} {at}h{long - 4:.1f}a4 4 0 0 1 4 4v{BAR - 8}a4 4 0 0 1 -4 4h-{long - 4:.1f}z" fill="{theme[colour]}"/>'
            )
            out.append(f'<text x="{LEFT + long + 7:.1f}" y="{at + 11.5}" font-size="12.5" fill="{theme["ink"]}">{unit(number)}</text>')
    out.append(f'<path d="M{LEFT} {top}V{height - 12}" stroke="{theme["line"]}"/></svg>')
    return "\n".join(out) + "\n"


docs = pathlib.Path(__file__).parent.parent / "docs"
docs.mkdir(exist_ok=True)
for theme in (LIGHT, DARK):
    charts = {
        "aniqlik": ("Xato yozilgan so‘zlar", "100 ta so‘zdan nechtasi xato. Kamroq bo‘lsa yaxshi.", ACCURACY,
                    [("O‘rnatilgan model", "one"), ("Aniqroq model (Mac, ixtiyoriy)", "two")], lambda n: f"{n:.1f}"),
        "kutish": ("Tugma qo‘yib yuborilgandan matngacha", "Millisekund, M2 Pro. Kamroq bo‘lsa yaxshi.", WAIT,
                   [("0.1", "old"), ("Hozir", "one")], lambda n: f"{n} ms"),
        "tezlik": ("Fayl ovozdan necha marta tez o‘giriladi", "O‘rnatilgan model. M2 Pro’dan boshqalari GitHub’ning virtual kompyuterlari.",
                   SPEED, [("", "one")], lambda n: f"{n}×"),
    }
    for name, arguments in charts.items():
        (docs / f"{name}-{theme['name']}.svg").write_text(chart(theme, *arguments), encoding="utf-8")
