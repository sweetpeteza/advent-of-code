"""index.py days.json out.html: build the page that links to every day.

days.json: {"year": 2027, "days": [{"day": 1, "name": "...", "summary": "...",
"part1": "...", "part2": "...", "href": "aoc-2027-day-1.html"}]}
Keep it outside this public repo, because it holds the answers.
"""
import json, sys
from kit import CSS, esc

LIST_CSS = '''.days{list-style:none;margin:20px 0 0;padding:0;display:grid;gap:10px;grid-template-columns:repeat(auto-fill,minmax(min(100%,340px),1fr))}.days a{display:flex;gap:14px;height:100%;box-sizing:border-box;padding:14px 16px;background:var(--card);border:1px solid var(--line);border-radius:12px;color:var(--ink);text-decoration:none}.days a:hover,.days a:focus-visible{border-color:var(--p1);outline:none;box-shadow:0 0 0 1px var(--p1)}.num{flex:0 0 34px;font-size:24px;font-weight:700;line-height:1.2;text-align:right;color:var(--ink2)}.txt{min-width:0}.txt>*{display:block}.d{color:var(--ink2);font-size:15px;line-height:1.4;margin:2px 0 8px}.a{font-size:13px;line-height:1.6;font-variant-numeric:tabular-nums;font-weight:600}.a>span{display:block;overflow-wrap:anywhere}.a i{font-style:normal;font-weight:400;color:var(--ink2);margin-right:6px}'''


def card(d):
    parts = ''.join(
        f'<span><i>Part {n}</i> {esc(str(d[f"part{n}"]))}</span>' for n in (1, 2) if d.get(f'part{n}')
    )
    return (
        f'<li><a href="{esc(d["href"])}"><span class="num">{d["day"]}</span><span class="txt">'
        f'<b>{esc(d["name"])}</b><span class="d">{esc(d["summary"])}</span>'
        f'<span class="a">{parts}</span></span></a></li>'
    )


def index(year, days):
    title = f'Advent of Code {year}'
    return (
        '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width,initial-scale=1">'
        f'<title>{title}</title><style>{CSS}{LIST_CSS}</style></head><body><main><h1>{title}</h1>'
        '<p class="sub">Pick a day to see how its solutions work.</p>'
        f'<ul class="days">{"".join(map(card, days))}</ul></main></body></html>'
    )


if __name__ == '__main__':
    data = json.load(open(sys.argv[1]))
    open(sys.argv[2], 'w').write(index(data['year'], data['days']))
