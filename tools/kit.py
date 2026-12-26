import math,json,os
from html import escape as esc
CSS='''
:root{color-scheme:light;--page:#f9f9f9;--card:#fff;--ink:#191919;--ink2:#666;--line:#e7e7e7;--axis:#c2c2c2;--p1:#257de0;--p2:#f47230;--mut:#c2c2c2}
@media(prefers-color-scheme:dark){:root{color-scheme:dark;--page:#0b0b0b;--card:#191919;--ink:#efefef;--ink2:#9c9c9c;--line:#303030;--axis:#474747;--p1:#338ced;--p2:#e76624;--mut:#5a5a5a}}
*{box-sizing:border-box}body{margin:0;background:var(--page);color:var(--ink);font:16px/1.5 system-ui,-apple-system,"Segoe UI",sans-serif}
main{max-width:600px;margin:0 auto;padding:24px 16px 56px}h1{font-size:26px;line-height:1.2;margin:0 0 6px}h2{font-size:21px;margin:40px 0 4px}h3{font-size:16px;margin:0 0 4px}p{margin:0 0 12px}.sub{color:var(--ink2)}
section{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:16px;margin:12px 0}
svg{display:block;width:100%;height:auto;margin:8px auto;overflow:visible}.wheel svg{max-width:280px}
.val{font-size:12px;font-weight:600;fill:var(--ink)}.tick{font-size:11px;fill:var(--ink2)}.axis{stroke:var(--axis)}.arc{fill:none;stroke:var(--ink2);stroke-width:2;stroke-linecap:round}.ink{fill:var(--ink)}.ink2{fill:var(--ink2)}
path.p1{fill:var(--p1)}path.p2{fill:var(--p2)}path.mut{fill:var(--mut)}.hit{fill:transparent;outline:none}.hit:hover,.hit:focus{fill:var(--ink);fill-opacity:.08}
.flow{list-style:none;margin:8px 0 0;padding:0;display:grid;grid-template-columns:1fr 1fr;gap:12px;counter-reset:n}.flow li{font-size:14px;color:var(--ink2);border-top:2px solid var(--axis);padding-top:6px;counter-increment:n}.flow b{display:block;color:var(--ink);font-size:15px}.flow b:before{content:counter(n) ". "}
.key{display:flex;flex-wrap:wrap;gap:4px 16px;font-size:13px;color:var(--ink2)}.key span:before{content:"";display:inline-block;width:10px;height:10px;border-radius:3px;margin-right:6px;background:var(--c)}
.mult{display:flex;flex-wrap:wrap;align-items:center;gap:8px;margin:6px 0 18px}.mult span{border-left:3px solid var(--c);padding-left:8px;line-height:1.2}.mult.p1{--c:var(--p1)}.mult.p2{--c:var(--p2)}.mult small{display:block;color:var(--ink2);font-size:12px}.mult i{font-style:normal;color:var(--ink2)}.mult:last-child{margin-bottom:0}
.dot{fill:var(--ink2);fill-opacity:.55}.sq1{fill:var(--p1);fill-opacity:.25;stroke:var(--p1);stroke-width:2}.sq2{fill:var(--p2);fill-opacity:.22;stroke:var(--p2);stroke-width:2}.side{fill:none;stroke:var(--ink);stroke-width:2}.want{fill:var(--card);stroke:var(--ink);stroke-width:2}.big1,.big2{fill:none;stroke-width:1.2}.big1{stroke:var(--p1)}.big2{stroke:var(--p2)}.minis{display:grid;grid-template-columns:repeat(3,1fr);gap:8px}figure{margin:0;text-align:center}figcaption{font-size:12px;color:var(--ink2)}
.scroll{overflow-x:auto}table{border-collapse:collapse;font-size:14px;width:100%;font-variant-numeric:tabular-nums}th,td{text-align:left;padding:6px 8px 6px 0;border-bottom:1px solid var(--line)}th{color:var(--ink2);font-weight:500}td.n{text-align:right;font-weight:600}
details{font-size:14px;margin-top:8px}summary{color:var(--ink2);cursor:pointer}code{font:0.92em ui-monospace,Menlo,monospace}
#tip{position:fixed;pointer-events:none;background:var(--ink);color:var(--page);font-size:13px;padding:5px 9px;border-radius:6px;display:none;max-width:240px}
.fold{display:flex;justify-content:space-between;align-items:flex-start;gap:12px;padding:12px 0;border-top:1px solid var(--line)}pre{overflow-x:auto;font:13px/1.5 ui-monospace,Menlo,monospace;margin:0}ol.steps{margin:0;padding-left:20px}ol.steps li{margin-bottom:8px}.good{fill:none;stroke:#0aac23;stroke-width:2.5}.bad{fill:none;stroke:#dc3c3d;stroke-width:2.5}'''
JS='''const t=document.getElementById('tip');const show=e=>{const r=e.target.getBoundingClientRect();t.textContent=e.target.dataset.tip;t.style.display='block';t.style.left=Math.max(8,Math.min(innerWidth-t.offsetWidth-8,r.left+r.width/2-t.offsetWidth/2))+'px';t.style.top=Math.max(8,r.top-t.offsetHeight-6)+'px'};const hide=()=>t.style.display='none';document.querySelectorAll('.hit').forEach(h=>{h.addEventListener('pointerenter',show);h.addEventListener('focus',show);h.addEventListener('pointerleave',hide);h.addEventListener('blur',hide)});addEventListener('scroll',hide)'''
def svg(w,h,body,label):
    return f'<svg viewBox="0 0 {w} {h}" role="img" aria-label="{esc(label)}">{body}</svg>'
def table(heads,rows):
    return '<details><summary>Show as a table</summary><div class="scroll"><table><tr>'+''.join(f'<th>{esc(str(h))}</th>' for h in heads)+'</tr>'+''.join('<tr>'+''.join(f'<td>{esc(str(c))}</td>' for c in r)+'</tr>' for r in rows)+'</table></div></details>'
def columns(vals,cls,tip,axis,label,w=340,ph=120):
    n=len(vals); band=w/n; m=max(v for _,v in vals); top_=18; b=''
    for i,(k,v) in enumerate(vals):
        cx=band*i+band/2; h=max(2,ph*v/m) if v else 0; y=top_+ph-h; r=min(4,h/2)
        if v:
            b+=f'<path class="{cls(k)}" d="M{cx-12} {top_+ph}V{y+r}Q{cx-12} {y} {cx-12+r} {y}H{cx+12-r}Q{cx+12} {y} {cx+12} {y+r}V{top_+ph}Z"/>'
        b+=f'<text x="{cx}" y="{y-5 if v else top_+ph-5}" text-anchor="middle" class="val">{v}</text><text x="{cx}" y="{top_+ph+16}" text-anchor="middle" class="tick">{k}</text>'
        b+=f'<rect class="hit" tabindex="0" x="{band*i}" y="0" width="{band}" height="{top_+ph+20}" data-tip="{esc(tip(k,v))}"/>'
    b+=f'<line class="axis" x1="0" x2="{w}" y1="{top_+ph}" y2="{top_+ph}"/><text x="{w/2}" y="{top_+ph+34}" text-anchor="middle" class="tick">{axis}</text>'
    return svg(w,top_+ph+40,b,label)
def hbars(rows,cls,label):
    m=max(v for _,v,_,_ in rows); b=''; w=340
    for i,(name,v,txt,pick) in enumerate(rows):
        y=i*44; L=max(3,250*v/m); rr=min(4,L/2)
        tc='val' if pick else 'tick'; bc=cls if pick else 'mut'
        b+=f'<text x="0" y="{y+13}" class="{tc}" style="font-size:13px">{esc(name)}</text>'
        b+=f'<path class="{bc}" d="M0 {y+20}H{L-rr:.1f}Q{L:.1f} {y+20} {L:.1f} {y+20+rr:.1f}V{y+34-rr:.1f}Q{L:.1f} {y+34} {L-rr:.1f} {y+34}H0Z"/><text x="{L+7:.1f}" y="{y+31}" class="val">{txt}</text>'
        b+=f'<rect class="hit" tabindex="0" x="0" y="{y}" width="{w}" height="38" data-tip="{esc(txt)}: {esc(name)}"/>'
    return svg(w,len(rows)*44-4,b,label+': '+', '.join(f'{n} {t}' for n,_,t,_ in rows))

def answers(rows):
    """rows: (part, what it asks, answer)"""
    return '<section><table><tr><th>Part</th><th>Question</th><th style="text-align:right">Answer</th></tr>'+''.join(f'<tr><td>{p}</td><td>{esc(q)}</td><td class="n">{esc(str(a))}</td></tr>' for p,q,a in rows)+'</table></section>'
def section(title,body): return f'<section><h3>{title}</h3>{body}</section>'
def p(text): return f'<p class="sub">{text}</p>'
def h2(title,sub=''): return f'<h2>{title}</h2>'+(p(sub) if sub else '')
def page(year,day,name,intro,body,extra_css=''):
    t=f'AoC {year} day {day}: explained'
    return f'<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{t}</title><style>{CSS}{extra_css}</style></head><body><main><h1>Day {day}: {esc(name)}</h1><p class="sub">{intro}</p>{body}</main><div id="tip" role="status"></div><script>{JS}</script></body></html>'
def timings(path):
    """{variant name: median in microseconds}; empty if timings.py hasn't run yet"""
    return json.load(open(path)) if os.path.exists(path) else {}
def human(us):
    return f'{us/1000:.3g} ms' if us>=1000 else f'{us:.3g} µs' if us>=1 else f'{us*1000:.3g} ns'
