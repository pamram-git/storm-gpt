#!/usr/bin/env python3
"""Player documentation of STORM: builds one self-contained HTML page per volume from the
Markdown sources of docs/manuel/<volume>/ (fonts, banner and pictures embedded).

Usage: python3 tools/manual/build.py vol2 --out <dir>/storm-manuel-vol2.html

Sources: one Markdown file per sub-chapter, sorted by name. Blocks:
  :::fiche Title ... :::     behaviour card (labels **Déclenchement** : … one per line)
  :::conseil ... :::         playing tip
  :::attention ... :::       warning
Chapter openers get a picture from assets/ when the file name starts with a known prefix.
"""
import argparse, base64, datetime, html, pathlib, re, sys
import markdown

ROOT = pathlib.Path(__file__).resolve().parents[2]
HERE = pathlib.Path(__file__).resolve().parent
FONTS = ROOT / "tools/datasheet/assets/fonts"

VOLUMES = {
    "vol1": ("Prise en main", "Volume 1 · Apprendre à jouer"),
    "vol2": ("Manuel de référence", "Volume 2 · Comportements des unités et de l'IA"),
    "vol3": ("L'IA adverse", "Volume 3 · Commandement, doctrines et décisions"),
    "vol4": ("Création de scénarios", "Volume 4 · Éditeur et fichier de scénario"),
}
VOLUMES_EN = {
    "vol1": ("Getting Started", "Volume 1 · Learning to play"),
    "vol2": ("Reference Manual", "Volume 2 · Unit and AI behaviours"),
    "vol3": ("The Opposing AI", "Volume 3 · Command, doctrines and decisions"),
    "vol4": ("Scenario Creation", "Volume 4 · Editor and scenario file"),
}
GROUPS_EN = {"vol2": {"2": "Air", "3": "Naval and submarine", "4": "Land", "5": "Sensors",
                      "6": "Engagements", "7": "Space", "8": "Networks and electronic warfare",
                      "9": "Geopolitics and cyber"}}
MONTHS_EN = ["January", "February", "March", "April", "May", "June", "July", "August",
             "September", "October", "November", "December"]
# Words of the page itself, by language.
WORDS = {
    "fr": {"conseil": "Conseil", "attention": "Attention", "toc": "Sommaire", "light": "Thème clair", "dark": "Thème sombre"},
    "en": {"conseil": "Tip", "attention": "Caution", "toc": "Contents", "light": "Light theme", "dark": "Dark theme"},
}
LANG = "fr"


def source(vol, lang):
    """Markdown sources of a volume: docs/manuel/<vol> (French) or docs/manuel/en/<vol>."""
    return ROOT / "docs/manuel" / vol if lang == "fr" else ROOT / "docs/manuel" / lang / vol


# Picture shown at the head of a chapter, by the first digit(s) of the file name.
OPENERS = {"vol2": {"2": "air.webp", "3": "mer.webp", "4": "terre.webp", "5": "ge.webp", "7": "espace.webp", "8": "cmd.webp", "9": "geo.webp"},
           "vol3": {"1": "cmd.webp"}, "vol1": {"1": "terre.webp"}, "vol4": {"1": "geo.webp"}}
# Domain labels of the table of contents, by the first digit of the chapter number.
GROUPS = {"vol2": {"2": "Aérien", "3": "Naval et sous-marin", "4": "Terrestre", "5": "Capteurs",
                   "6": "Engagements", "7": "Espace", "8": "Réseaux et guerre électronique",
                   "9": "Géopolitique et cyber"}}
MONTHS = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août",
          "septembre", "octobre", "novembre", "décembre"]


def b64(path, mime):
    return f"data:{mime};base64," + base64.b64encode(path.read_bytes()).decode()


def blocks(text):
    """Turn the ::: blocks into HTML containers whose content stays Markdown."""
    out, stack = [], []
    for line in text.split("\n"):
        m = re.match(r"^:::(fiche|conseil|attention)\s*(.*)$", line.strip())
        if m:
            kind, title = m.groups()
            stack.append(kind)
            if kind == "fiche":
                out.append(f'<div class="fiche" markdown="1">\n<div class="fiche-h">{html.escape(title)}</div>\n')
            else:
                label = WORDS[LANG][kind]
                out.append(f'<div class="call {kind}" markdown="1">\n<div class="call-h">{label}</div>\n')
            continue
        if stack and stack[-1] == "fiche" and re.match(r"^\*\*[^*]{2,40}\*\*\s*:", line.strip()):
            out.append("")
        if line.strip() == ":::" and stack:
            stack.pop()
            out.append("\n</div>\n")
            continue
        out.append(line)
    # Markdown needs a blank line before a list that follows a paragraph line.
    fixed = []
    for line in out:
        if re.match(r"^\s*(?:[-*]|\d+\.)\s", line) and fixed and fixed[-1].strip() and not re.match(r"^\s*(?:[-*]|\d+\.)\s", fixed[-1]) and not fixed[-1].lstrip().startswith(("|", "<")):
            fixed.append("")
        fixed.append(line)
    return "\n".join(fixed)


def fiche_rows(h):
    """Inside a card, **Label** : text paragraphs become a two-column grid."""
    def card(m):
        body = m.group(2)
        body = re.sub(r"<p><strong>([^<]{2,40})</strong>\s*:\s*", r'<p class="row"><span class="lbl">\1</span><span class="val">', body)
        body = re.sub(r'(<p class="row">.*?)</p>', r"\1</span></p>", body, flags=re.S)
        return m.group(1) + body + "</div>"
    return re.sub(r'(<div class="fiche">\s*<div class="fiche-h">.*?</div>)(.*?)</div>', card, h, flags=re.S)


def order(path):
    """Numeric prefixes first, by value (10-, 20-, ..., 170-), then the others (A0-, B0-...) by name."""
    m = re.match(r"^(\d+)", path.name)
    return (0, int(m.group(1)), path.name) if m else (1, 0, path.name)


def build(vol, out, date, lang="fr"):
    global LANG
    LANG = lang
    src = source(vol, lang)
    imgs = ROOT / "docs/manuel" / vol  # pictures are shared by both languages
    files = sorted(src.glob("*.md"), key=order)
    if lang != "fr" and files:
        # A chapter not yet translated is taken from the French volume, so that no chapter is missing.
        have = {f.name for f in files}
        files = sorted(files + [f for f in source(vol, "fr").glob("*.md") if f.name not in have], key=order)
    if not files:
        sys.exit(f"no sources in {src}")
    md = markdown.Markdown(extensions=["tables", "fenced_code", "attr_list", "md_in_html", "toc", "sane_lists"],
                           extension_configs={"toc": {"slugify": slug, "toc_depth": "1-3"}})
    parts, toc = [], []
    for f in files:
        text = f.read_text(encoding="utf-8")
        prefix = f.name[0]
        opener = OPENERS.get(vol, {}).get(prefix) if re.match(r"^\d0-", f.name) else None
        md.reset()
        body = fiche_rows(md.convert(blocks(text)))
        body = re.sub(r'src="(img/[^"]+\.webp)"', lambda m: f'src="{b64((src if (src / m.group(1)).exists() else imgs) / m.group(1), "image/webp")}"', body)
        body = re.sub(r'<p>(<img [^>]*alt="([^"]*)"[^>]*>)</p>', r'<figure>\1<figcaption>\2</figcaption></figure>', body)
        if opener:
            body = f'<div class="opener" style="background-image:url({b64(HERE / "assets" / opener, "image/webp")})"></div>\n' + body
        parts.append(f'<section class="chap" id="f-{f.stem}">\n{body}\n</section>')
        for tok in md.toc_tokens:
            if tok["level"] == 1:
                # A chapter title: a group label of its own (volumes without GROUPS), then its sections.
                if vol not in GROUPS:
                    toc.append({"group": tok["name"]})
                toc.extend(tok["children"])
            else:
                toc.append(tok)
    title, subtitle = (VOLUMES if lang == "fr" else VOLUMES_EN)[vol]
    groups = GROUPS if lang == "fr" else GROUPS_EN
    nav, group = [], None
    for t in toc:
        if "group" in t:
            nav.append(f'<li class="grp">{t["group"]}</li>')
            continue
        g = groups.get(vol, {}).get(t["name"][:1])
        if g and g != group:
            nav.append(f'<li class="grp">{g}</li>')
            group = g
        nav.append(f'<li><a href="#{t["id"]}">{t["name"]}</a>')
        if t["children"]:
            nav.append("<ul>" + "".join(f'<li><a href="#{c["id"]}">{c["name"]}</a></li>' for c in t["children"]) + "</ul>")
        nav.append("</li>")
    words = len(re.sub(r"<[^>]+>", " ", "".join(parts)).split())
    page = TEMPLATE
    rep = {
        "{{title}}": title, "{{subtitle}}": subtitle, "{{date}}": date, "{{lang}}": lang,
        "{{w_light}}": WORDS[lang]["light"], "{{w_dark}}": WORDS[lang]["dark"], "{{w_toc}}": WORDS[lang]["toc"],
        "{{nav}}": "".join(nav), "{{body}}": "\n".join(parts),
        "{{banner}}": b64(HERE / "assets/banner.webp", "image/webp"),
        "{{logo}}": b64(HERE / "assets/logo-engine.svg", "image/svg+xml"),
        "{{f_reg}}": b64(FONTS / "IBMPlexSansCondensed-Regular.woff2", "font/woff2"),
        "{{f_semi}}": b64(FONTS / "IBMPlexSansCondensed-SemiBold.woff2", "font/woff2"),
        "{{f_disp}}": b64(FONTS / "michroma-400.woff2", "font/woff2"),
    }
    for k, v in rep.items():
        page = page.replace(k, v)
    pathlib.Path(out).write_text(page, encoding="utf-8")
    print(f"{out}: {len(page) // 1024} kB, {len(files)} files, about {words} words (~{words // 330} pages)")


def slug(value, separator="-"):
    import unicodedata
    v = unicodedata.normalize("NFKD", value).encode("ascii", "ignore").decode()
    m = re.match(r"^(\d+(?:\.\d+)*)", v.strip())
    if m:
        return "s" + m.group(1).replace(".", "-")
    return re.sub(r"[^a-z0-9]+", separator, v.lower()).strip(separator)


TEMPLATE = r"""<!DOCTYPE html>
<html lang="{{lang}}" data-theme="dark"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>STORM — {{title}}</title>
<style>
@font-face{font-family:Plex;src:url({{f_reg}}) format("woff2");font-weight:400}
@font-face{font-family:Plex;src:url({{f_semi}}) format("woff2");font-weight:600}
@font-face{font-family:Michroma;src:url({{f_disp}}) format("woff2")}
:root{--f-body:Plex,system-ui,sans-serif;--f-display:Michroma,Plex,sans-serif;--f-mono:ui-monospace,Consolas,monospace}
[data-theme=dark]{--bg:#16181b;--surface:#1e2125;--raise:#24282d;--ink:#dfe1e4;--muted:#a6abb1;--line:#363b41;--accent:#86a6bf;--accent-soft:#232d36;--amber:#c7a458;--amber-soft:#2d2818;--ok:#93ae84;--ok-soft:#1f2a1c;--warn:#d08a6a;--warn-soft:#2e1f19}
[data-theme=light]{--bg:#f4f3ef;--surface:#ffffff;--raise:#f9f8f5;--ink:#22252a;--muted:#5d636b;--line:#d9d6cf;--accent:#3d6687;--accent-soft:#e6eef4;--amber:#8f6a1c;--amber-soft:#f6efdc;--ok:#4e7340;--ok-soft:#e8f0e3;--warn:#9c4a2a;--warn-soft:#f7e6de}
*{box-sizing:border-box}
html{scroll-behavior:smooth;scroll-padding-top:16px}
body{margin:0;background:var(--bg);color:var(--ink);font:400 16.5px/1.62 var(--f-body)}
a{color:var(--accent);text-decoration:none}a:hover{text-decoration:underline}
.wrap{max-width:1320px;margin:0 auto;padding:24px 28px 80px}
/* banner */
.banner{position:relative;aspect-ratio:4/1;border:1px solid var(--line);background:#101214 center/cover no-repeat;overflow:hidden}
.banner::before{content:"";position:absolute;inset:0;background:linear-gradient(90deg,rgba(10,11,13,.92) 0%,rgba(10,11,13,.65) 38%,rgba(10,11,13,.05) 75%)}
.banner .ticks{position:absolute;left:4.5%;right:4.5%;top:7%;height:10px;background:repeating-linear-gradient(90deg,rgba(220,224,228,.55) 0 1px,transparent 1px 26px);opacity:.6}
.banner .c{position:absolute;width:24px;height:24px;border-color:rgba(220,224,228,.7);border-style:solid}
.banner .c.tl{left:16px;top:16px;border-width:2px 0 0 2px}.banner .c.tr{right:16px;top:16px;border-width:2px 2px 0 0}
.banner .c.bl{left:16px;bottom:16px;border-width:0 0 2px 2px}.banner .c.br{right:16px;bottom:16px;border-width:0 2px 2px 0}
.banner .t{position:absolute;left:5%;top:50%;transform:translateY(-50%);width:58%}
figure{margin:1.4em auto;text-align:center;break-inside:avoid}
figure img{max-width:100%;border:1px solid var(--line,#444);border-radius:6px;box-shadow:0 6px 18px rgba(0,0,0,.35)}
figcaption{font-size:.85em;opacity:.75;margin-top:.4em;font-style:italic}
.banner .t img{width:56%;display:block;filter:drop-shadow(0 4px 14px rgba(0,0,0,.6))}
.banner .t h1{margin:2.2% 0 0;font:400 clamp(15px,2.1vw,30px)/1.2 var(--f-display);letter-spacing:.12em;white-space:nowrap;color:#c7a458;text-transform:uppercase}
.banner .t p{margin:1.2% 0 0;font:400 clamp(11px,1.15vw,17px)/1.3 var(--f-body);color:#d8dbdf}
.banner .geo{position:absolute;right:5%;top:15%;text-align:right;font:400 clamp(9px,.9vw,13px)/1.4 var(--f-body);color:rgba(220,224,228,.75);letter-spacing:.08em}
.meta{display:flex;justify-content:space-between;gap:16px;align-items:center;margin:12px 0 0;font:600 .78rem var(--f-body);letter-spacing:.12em;text-transform:uppercase;color:var(--muted)}
.meta button{font:600 .75rem var(--f-body);letter-spacing:.1em;text-transform:uppercase;background:var(--surface);color:var(--ink);border:1px solid var(--line);padding:6px 12px;cursor:pointer}
/* layout */
.layout{display:grid;grid-template-columns:290px minmax(0,1fr);gap:40px;margin-top:28px}
nav.toc{position:sticky;top:16px;align-self:start;max-height:calc(100vh - 32px);overflow:auto;border-right:1px solid var(--line);padding-right:16px;font-size:.88rem}
nav.toc .h{font:400 .8rem var(--f-display);letter-spacing:.14em;text-transform:uppercase;color:var(--amber);margin:0 0 10px}
nav.toc ul{list-style:none;margin:0;padding:0}nav.toc li{margin:3px 0}
nav.toc>ul>li>a{font-weight:600;color:var(--ink)}
nav.toc ul ul{display:none;margin:2px 0 8px 12px;border-left:1px solid var(--line);padding-left:10px}nav.toc li.open>ul{display:block}nav.toc li.grp{font:400 .68rem var(--f-display);letter-spacing:.16em;text-transform:uppercase;color:var(--muted);margin:16px 0 6px}
nav.toc ul ul a{color:var(--muted)}nav.toc a.on{color:var(--amber)}
main{max-width:900px}
/* text */
main h1{font:400 1.9rem/1.25 var(--f-display);letter-spacing:.06em;color:var(--amber);margin:64px 0 8px}.chap:first-child h1{margin-top:0}
h2{font:400 1.45rem/1.3 var(--f-display);letter-spacing:.06em;text-transform:uppercase;margin:56px 0 18px;padding-bottom:10px;border-bottom:1px solid var(--line)}
.chap:first-child h2{margin-top:0}
h3{font:600 1.2rem/1.35 var(--f-body);margin:34px 0 10px;color:var(--ink)}
h4{font:600 1rem var(--f-body);margin:22px 0 8px;color:var(--accent)}
p{margin:0 0 12px}ul,ol{margin:0 0 14px;padding-left:22px}li{margin:3px 0}
code{font:500 .86em var(--f-mono);background:var(--raise);border:1px solid var(--line);padding:0 4px;border-radius:3px}
pre{background:var(--raise);border:1px solid var(--line);border-radius:6px;padding:.8em 1em;overflow-x:auto;line-height:1.45}pre code{background:none;border:0;padding:0;font-size:.82em}
table{border-collapse:collapse;width:100%;margin:10px 0 18px;font-size:.92rem;background:var(--surface);border:1px solid var(--line)}
th,td{text-align:left;padding:7px 10px;border-bottom:1px solid var(--line);vertical-align:top}
th{font:600 .8rem var(--f-body);letter-spacing:.05em;text-transform:uppercase;color:var(--muted);background:var(--raise)}
.opener{height:190px;margin:8px 0 22px;border:1px solid var(--line);background:center/cover no-repeat;position:relative}
.opener::after{content:"";position:absolute;inset:0;background:linear-gradient(180deg,transparent 40%,var(--bg) 100%)}
/* cards */
.fiche{background:var(--surface);border:1px solid var(--line);border-left:3px solid var(--accent);margin:18px 0 22px;padding:0 0 6px}
.fiche-h{font:600 1.02rem var(--f-body);padding:10px 16px;background:var(--accent-soft);border-bottom:1px solid var(--line);color:var(--ink)}
.fiche-h::before{content:"FICHE";font:400 .66rem var(--f-display);letter-spacing:.16em;color:var(--accent);margin-right:12px;vertical-align:2px}
html[lang=en] .fiche-h::before{content:"CARD"}
.fiche>*:not(.fiche-h){margin-left:16px;margin-right:16px}
.fiche p.row{display:grid;grid-template-columns:150px 1fr;gap:14px;margin:0 16px;padding:8px 0;border-bottom:1px dashed var(--line)}
.fiche p.row:last-of-type{border-bottom:0}
.fiche .lbl{font:600 .8rem var(--f-body);letter-spacing:.04em;text-transform:uppercase;color:var(--muted);padding-top:2px}
.fiche table{margin:4px 0 10px}
.call{margin:16px 0 20px;padding:10px 16px 6px;border:1px solid var(--line);border-left:3px solid var(--ok);background:var(--ok-soft)}
.call.attention{border-left-color:var(--warn);background:var(--warn-soft)}
.call-h{font:400 .7rem var(--f-display);letter-spacing:.16em;text-transform:uppercase;color:var(--ok);margin:0 0 6px}
.call.attention .call-h{color:var(--warn)}
footer{margin-top:60px;padding-top:14px;border-top:1px solid var(--line);font-size:.8rem;color:var(--muted)}
@media (max-width:980px){.layout{grid-template-columns:1fr}nav.toc{position:static;max-height:none;border:0}.banner .t{width:70%}}
@media print{[data-theme]{--bg:#fff;--surface:#fff;--raise:#f6f6f6;--ink:#111;--muted:#555;--line:#ccc;--accent:#3d6687;--accent-soft:#e6eef4;--amber:#8f6a1c;--amber-soft:#f6efdc;--ok:#4e7340;--ok-soft:#e8f0e3;--warn:#9c4a2a;--warn-soft:#f7e6de}nav.toc,.meta button{display:none}.layout{display:block}.fiche,.call,table{break-inside:avoid}h2{break-before:page}}
</style></head>
<body><div class="wrap">
<header>
<div class="banner" style="background-image:url({{banner}})">
<div class="ticks"></div><i class="c tl"></i><i class="c tr"></i><i class="c bl"></i><i class="c br"></i>
<div class="geo">54°42′N 020°30′E<br>THEATER BALTIC / KALININGRAD</div>
<div class="t"><img src="{{logo}}" alt="STORM ENGINE"><h1>{{title}}</h1><p>{{subtitle}}</p></div>
</div>
<div class="meta"><span>STORM · Simulation of Theater Operations, Realistic &amp; Multidomains · {{date}}</span><button id="th" type="button">{{w_light}}</button></div>
</header>
<div class="layout">
<nav class="toc" aria-label="{{w_toc}}"><div class="h">{{w_toc}}</div><ul>{{nav}}</ul></nav>
<main>
{{body}}
<footer>STORM — {{title}} · {{subtitle}} · {{date}}</footer>
</main></div></div>
<script>
(function(){
  const r=document.documentElement,b=document.getElementById('th');
  const set=t=>{r.dataset.theme=t;b.textContent=t==='dark'?'{{w_light}}':'{{w_dark}}';try{localStorage.setItem('storm-manual-theme',t)}catch(e){}};
  try{const t=localStorage.getItem('storm-manual-theme');if(t)set(t)}catch(e){}
  b.addEventListener('click',()=>set(r.dataset.theme==='dark'?'light':'dark'));
  const links=[...document.querySelectorAll('nav.toc a')],map=new Map(links.map(a=>[a.getAttribute('href').slice(1),a]));
  const io=new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting){links.forEach(a=>a.classList.remove('on'));const a=map.get(e.target.id);if(a){a.classList.add('on');document.querySelectorAll('nav.toc li.open').forEach(l=>l.classList.remove('open'));let li=a.closest('nav.toc>ul>li');if(li)li.classList.add('open')}}}),{rootMargin:'0px 0px -75% 0px'});
  document.querySelectorAll('main h2[id],main h3[id]').forEach(h=>io.observe(h));
})();
</script>
</body></html>
"""

if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("volume", choices=sorted(VOLUMES))
    ap.add_argument("--out", required=True)
    ap.add_argument("--date", default=None)
    ap.add_argument("--lang", default="fr", choices=["fr", "en"])
    a = ap.parse_args()
    d = datetime.date.today()
    months = MONTHS if a.lang == "fr" else MONTHS_EN
    build(a.volume, a.out, a.date or f"{d.day} {months[d.month - 1]} {d.year}", a.lang)
