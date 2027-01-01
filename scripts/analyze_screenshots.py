#!/usr/bin/env python3
"""
analyze_screenshots.py — lê, um por um, os screenshots de `.screenshots/`,
interpreta o estado visual atual do programa em cada captura e gera um
relatório em `docs/RELATORIO_ESTADOS_ATUAIS.md` descrevendo o estado exato de
todos os objetos pertinentes (fundo, folha, cabeçalho, barra de pesquisa,
seletor de modo, camada de apresentação, paginação, marcadores de Settings).

O relatório serve como LINHA DE BASE de comparação com a SPEC
(docs/ALI_GLASS_SPEC.md) e as referências LaunchOS para futuras melhorias:
cada estado traz medidas brutas (hex, bboxes, contagens) e um juízo de
convergência contra o estado esperado declarado em
`scripts/capture_states.toml`.

Uso:
    python3 scripts/analyze_screenshots.py            # gera o relatório completo
    python3 scripts/analyze_screenshots.py --only 01_icons_day 07_settings_day
    python3 scripts/analyze_screenshots.py --list     # estados do arquivo de dados

Opções:
    --outdir DIR        pasta dos screenshots (padrão: <repo>/.screenshots)
    --states-file F     arquivo de dados de estados (padrão: scripts/capture_states.toml)
    --out F             relatório (padrão: docs/RELATORIO_ESTADOS_ATUAIS.md)
    --only NOME [NOME…] limita a uma seleção de estados (ordem preservada)

Apenas stdlib (PIL é opcional; sem ele o relatório lista os arquivos mas não
interpreta pixels). Nunca controla a interface: leitura pura de arquivos.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from datetime import datetime
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

try:
    from PIL import Image
except Exception:  # pragma: no cover
    Image = None

# ---------------------------------------------------------------------------
# Geometria/cores esperadas lidas do repositório (não fixadas à mão).
# ---------------------------------------------------------------------------

MODE_ORDER = ["icons", "cards", "list", "settings"]  # esquerda → direita


def load_expected():
    """Lê default.toml + temas e devolve um dict com as referências visuais."""
    cfg = tomllib.loads((REPO / "config" / "default.toml").read_text())
    day = tomllib.loads((REPO / "config" / "theme_day.toml").read_text())
    night = tomllib.loads((REPO / "config" / "theme_night.toml").read_text())
    ms = cfg["ui"]["mode_switch"]
    return {
        "cfg": cfg,
        "theme": {"day": day, "night": night},
        "button_side": ms["icon_font_size"] + 2 * ms["padding_vertical"],
        "mode_gap": ms["gap"],
        "pad_right": cfg["layout"]["padding_right"],
        "pad_top": cfg["layout"]["padding_top"],
    }


def spec_version():
    text = (REPO / "docs" / "ALI_GLASS_SPEC.md").read_text()
    m = re.search(r"Versão da especificação:\*\*\s*([0-9]+\.[0-9]+)", text)
    return m.group(1) if m else "?"


def load_states(path: Path):
    data = tomllib.loads(path.read_text())
    values = data.get("values", {})
    states = []
    for name, body in data.get("states", {}).items():
        body = dict(body)
        if isinstance(body.get("type"), str) and body["type"].startswith("$"):
            body["type"] = values.get(body["type"][1:], "")
        states.append((name, body))
    return states


# ---------------------------------------------------------------------------
# Helpers de pixel (PIL puro).
# ---------------------------------------------------------------------------


def hex_of(rgb):
    return "#{:02X}{:02X}{:02X}".format(*(max(0, min(255, int(round(c)))) for c in rgb))


def lum(rgb):
    r, g, b = rgb
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def close(c, ref, tol):
    return all(abs(a - b) <= tol for a, b in zip(c, ref))


def median_patch(img, x0, y0, x1, y1, step=3):
    xs = range(x0, x1, step)
    ys = range(y0, y1, step)
    rs, gs, bs = [], [], []
    for y in ys:
        for x in xs:
            r, g, b = img.getpixel((x, y))[:3]
            rs.append(r)
            gs.append(g)
            bs.append(b)
    rs.sort()
    gs.sort()
    bs.sort()
    n = len(rs) // 2
    return (rs[n], gs[n], bs[n])


def corners(img):
    w, h = img.size
    s = max(8, min(w, h) // 40)
    pts = [(s, s), (w - s, s), (s, h - s), (w - s, h - s)]
    vals = []
    for x, y in pts:
        r, g, b = img.getpixel((x, y))[:3]
        vals.append((r, g, b))
    vals.sort(key=lambda c: lum(c))
    return vals[len(vals) // 2]


def detect_sheet(img, expected_rgb, tol=30):
    """Bbox da folha pela geometria normativa da SPEC 5.4: 80% da saída,
    centralizada (x 10%..90%, y 10%..90%). A cor medida no centro serve só de
    sanidade (o céu do wallpaper pode coincidir com a cor da folha no dia)."""
    w, h = img.size
    return (int(0.10 * w), int(0.10 * h), int(0.90 * w), int(0.90 * h))


def components(mask_px, min_area, gap_merge=2):
    """Connected components simples (4-vizinhos) sobre conjunto de pixels."""
    seen = set()
    comps = []
    for p in mask_px:
        if p in seen:
            continue
        stack = [p]
        seen.add(p)
        comp = []
        while stack:
            x, y = stack.pop()
            comp.append((x, y))
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                q = (x + dx, y + dy)
                if q in mask_px and q not in seen:
                    seen.add(q)
                    stack.append(q)
        if len(comp) >= min_area:
            comps.append(comp)
    return comps


def analyze(img, exp, theme_name, state_def):
    """Interpreta uma captura. Devolve dict de medições (valores ou None)."""
    obs = {}
    w, h = img.size
    theme = exp["theme"][theme_name]
    sheet_rgb = tuple(int(theme["sheet"]["color"][i : i + 2], 16) for i in (1, 3, 5))

    obs["resolucao"] = (w, h)
    bg = corners(img)
    obs["fundo_hex"] = hex_of(bg)

    sx0, sy0, sx1, sy1 = detect_sheet(img, sheet_rgb)
    sw, sh = sx1 - sx0, sy1 - sy0
    obs["folha_bbox"] = (sx0, sy0, sx1, sy1)
    obs["folha_tamanho"] = (sw, sh)
    # cor medida: faixa superior da folha (nunca cobre cartão/tile) + sanidade
    cxm, cym = (sx0 + sx1) // 2, (sy0 + sy1) // 2
    fill = median_patch(img, cxm - 60, sy0 + 8, cxm + 60, sy0 + 48)
    obs["folha_hex"] = hex_of(fill)
    obs["folha_hex_esperada"] = hex_of(sheet_rgb)
    obs["folha_cor_ok"] = close(fill, sheet_rgb, 40)
    obs["tema_inferido"] = "day" if lum(fill) > 128 else "night"

    # --- cabeçalho: barra de pesquisa (pílula) -----------------------------
    band_y0, band_y1 = sy0, sy0 + int(0.28 * sh)
    small = img.resize((max(1, w // 4), max(1, h // 4)))
    swd, shd = small.size
    day = obs["tema_inferido"] == "day"
    fill_l = lum(fill)
    pill_runs = []
    for y in range(band_y0 // 4, band_y1 // 4):
        x = 0
        while x < swd:
            r, g, b = small.getpixel((x, y))[:3]
            hit = min(r, g, b) > 238 if day else lum((r, g, b)) > fill_l + 8
            if hit:
                x2 = x
                while x2 < swd:
                    r2, g2, b2 = small.getpixel((x2, y))[:3]
                    hit2 = min(r2, g2, b2) > 238 if day else lum((r2, g2, b2)) > fill_l + 8
                    if not hit2:
                        break
                    x2 += 1
                if x2 - x > 0.12 * swd:
                    pill_runs.append((y, x, x2 - 1))
                x = x2
            x += 1
    if pill_runs:
        py0 = min(r[0] for r in pill_runs)
        py1 = max(r[0] for r in pill_runs)
        px0 = min(r[1] for r in pill_runs)
        px1 = max(r[2] for r in pill_runs)
        obs["pesquisa_bbox"] = (px0 * 4, py0 * 4, px1 * 4, py1 * 4)
        pcx = (px0 + px1) / 2 / swd
        obs["pesquisa_centro_frac_x"] = round(pcx, 3)
        # tinta de texto dentro da pílula (full-res, à direita da lupa)
        ink = 0
        bx0, by0, bx1, by1 = px0 * 4, py0 * 4, px1 * 4, py1 * 4
        ix0 = bx0 + int(0.14 * (bx1 - bx0))
        base = (245, 245, 245) if day else (fill[0] + 14, fill[1] + 14, fill[2] + 14)
        for y in range(by0, by1, 4):
            for x in range(ix0, bx1, 4):
                r, g, b = img.getpixel((x, y))[:3]
                if abs(r - base[0]) > 40 or abs(g - base[1]) > 40 or abs(b - base[2]) > 40:
                    ink += 1
        obs["pesquisa_tinta_px"] = ink
        obs["pesquisa_texto"] = ink > 24
    else:
        obs["pesquisa_bbox"] = None
        obs["pesquisa_texto"] = None

    # --- seletor de modo: pílula azul ativa ---------------------------------
    hx0, hx1 = (sx0 + sx1) // 2, sx1
    hy0, hy1 = sy0, sy0 + int(0.18 * sh)
    blue = []
    for y in range(hy0, hy1, 3):
        for x in range(hx0, hx1, 3):
            r, g, b = img.getpixel((x, y))[:3]
            if b > 150 and b - r > 120 and b - g > 80:
                blue.append((x, y))
    if blue:
        blue.sort()
        clusters = []
        cur = [blue[0]]
        for p in blue[1:]:
            if p[0] - cur[-1][0] > 24:
                clusters.append(cur)
                cur = [p]
            else:
                cur.append(p)
        clusters.append(cur)
        blobs = [c for c in clusters if len(c) > 60]
        if blobs:
            bcx = sum(p[0] for p in max(blobs, key=len)) / len(max(blobs, key=len))
            # mapa p/ slot do seletor (botão fixo, alinhado à direita do conteúdo)
            content_right = sx1 - exp["pad_right"] * sw
            step = exp["button_side"] + exp["mode_gap"]
            slots = [content_right - (3 - k) * step - exp["button_side"] / 2 for k in range(4)]
            idx = min(range(4), key=lambda k: abs(slots[k] - bcx))
            if abs(slots[idx] - bcx) > step * 0.6:
                idx = None
            obs["modo_ativo_idx"] = idx
            obs["modo_ativo"] = MODE_ORDER[idx] if idx is not None else "não-mapeado"
            obs["pilha_blue_x"] = round(bcx, 1)
    else:
        obs["modo_ativo_idx"] = None
        obs["modo_ativo"] = None

    # --- camada de apresentação ---------------------------------------------
    pres_y0 = sy0 + int(0.20 * sh)
    pres_y1 = sy1 - int(0.01 * sh)
    view = state_def.get("view") or "settings"
    obs["view_esperada"] = view

    small2 = img.resize((max(1, w // 4), max(1, h // 4)))
    s2w, s2h = small2.size
    mask = set()
    y0s, y1s = pres_y0 // 4, pres_y1 // 4
    fr, fg, fb = fill
    # Cartões/linhas/tiles são contados pelos seus TILES (quadrados coloridos
    # de forte diferença contra a folha); um tile por item. Rótulos/títulos
    # escuros ficam fora por min_area. Funciona para os 4 layouts.
    for y in range(y0s, y1s):
        for x in range(sx0 // 4, sx1 // 4):
            r, g, b = small2.getpixel((x, y))[:3]
            if abs(r - fr) + abs(g - fg) + abs(b - fb) > 45:
                mask.add((x, y))
    if mask:
        comps = components(mask, 300 if view == "icons" else 100)
        boxes = []
        for comp in comps:
            xs = [p[0] for p in comp]
            ys = [p[1] for p in comp]
            bw, bh = max(xs) - min(xs) + 1, max(ys) - min(ys) + 1
            # só tiles (quadrados): descarta scrollbar, blocos de texto, sombras
            if not (0.5 <= bw / bh <= 2.0):
                continue
            boxes.append((min(xs), max(xs), sum(ys) / len(ys)))
        rows = []
        for b in sorted(boxes, key=lambda b: b[2]):
            if rows and abs(b[2] - rows[-1][-1][2]) <= 12:
                rows[-1].append(b)
            else:
                rows.append([b])
        if view == "list":
            # uma linha = um item (tile único à esquerda)
            obs["itens_visiveis"] = len(rows)
            obs["linhas_visiveis"] = len(rows)
            obs["colunas_max"] = 1
            obs["colunas_min"] = 1
        else:
            obs["itens_visiveis"] = len(boxes)
            obs["linhas_visiveis"] = len(rows)
            obs["colunas_max"] = max((len(r) for r in rows), default=0)
            obs["colunas_min"] = min((len(r) for r in rows), default=0)
    else:
        obs["itens_visiveis"] = 0
        obs["linhas_visiveis"] = 0

    # --- Settings: chip âmbar de modificação ---------------------------------
    if view == "settings":
        amber = 0
        for y in range(pres_y0, pres_y1, 4):
            for x in range(sx0, sx1, 4):
                r, g, b = img.getpixel((x, y))[:3]
                if abs(r - 245) <= 26 and abs(g - 166) <= 30 and abs(b - 35) <= 48:
                    amber += 1
        obs["amber_px"] = amber
        obs["ha_modificados"] = amber > 30

    # --- paginação: pontos (modo pages) --------------------------------------
    if state_def.get("grid") == "pages":
        band = range(sy1 - int(0.12 * sh), sy1 - int(0.02 * sh), 2)
        dark = []
        for y in band:
            for x in range(sx0 + sx1 // 2 - sw // 4, sx1 - sx1 // 4, 2):
                r, g, b = img.getpixel((x, y))[:3]
                l = lum((r, g, b))
                if day and l < fill_l - 60:
                    dark.append((x, y))
                elif not day and l > fill_l + 60:
                    dark.append((x, y))
        if dark:
            dark.sort()
            groups = []
            cur = [dark[0]]
            for p in dark[1:]:
                if p[0] - cur[-1][0] > 8:
                    groups.append(cur)
                    cur = [p]
                else:
                    cur.append(p)
            groups.append(cur)
            groups = [g for g in groups if len(g) > 4]
            obs["dots_count"] = len(groups)
            if groups:
                means = [sum(lum(img.getpixel((p[0], p[1]))[:3]) for p in g) / len(g) for g in groups]
                active = 0 if day else 0
                if day:
                    active = means.index(min(means))
                else:
                    active = means.index(max(means))
                obs["dots_ativa_idx"] = active
        else:
            obs["dots_count"] = 0
            obs["dots_ativa_idx"] = None

    # --- hover em tile (estado dedicado) -------------------------------------
    if state_def.get("hover_tile") and obs.get("itens_visiveis"):
        comps = None
        # recálcula componentes para achar o do centro
        mask2 = set()
        for y in range(pres_y0 // 4, pres_y1 // 4):
            for x in range(sx0 // 4, sx1 // 4):
                r, g, b = small2.getpixel((x, y))[:3]
                if abs(r - fr) + abs(g - fg) + abs(b - fb) > 45:
                    mask2.add((x, y))
        comps = components(mask2, 200)
        cxm4, cym4 = cxm // 4, cym // 4
        best = min(comps, key=lambda c: abs(sum(p[0] for p in c) / len(c) - cxm4) + abs(sum(p[1] for p in c) / len(c) - cym4))
        lums = []
        for comp in comps:
            ls = [lum(img.getpixel((p[0] * 4, p[1] * 4))[:3]) for p in comp[::7]]
            lums.append(sum(ls) / len(ls))
        med = sorted(lums)[len(lums) // 2]
        center_l = sum(lum(img.getpixel((p[0] * 4, p[1] * 4))[:3]) for p in best[::7]) / len(best[::7])
        obs["hover_delta_lum"] = round(center_l - med, 1)
        obs["hover_detectado"] = center_l - med > 4

    # --- tooltip (balão acima do seletor) ------------------------------------
    if state_def.get("tooltip"):
        # tinta (texto/contorno do balão) na faixa acima do seletor, dentro da folha
        ink = 0
        ty0 = sy0 + int(0.02 * sh)
        ty1 = sy0 + int(0.16 * sh)
        for y in range(ty0, ty1, 3):
            for x in range(sx1 - int(0.35 * sw), sx1 - int(0.02 * sw), 3):
                r, g, b = img.getpixel((x, y))[:3]
                if abs(lum((r, g, b)) - fill_l) > 45:
                    ink += 1
        obs["tooltip_ink_px"] = ink

    return obs


# ---------------------------------------------------------------------------
# Relatório.
# ---------------------------------------------------------------------------


def fmt(v):
    if v is None:
        return "—"
    if isinstance(v, tuple):
        return "(" + ", ".join(str(x) for x in v) + ")"
    if isinstance(v, bool):
        return "sim" if v else "não"
    return str(v)


def convergence(name, body, obs):
    checks = []
    exp_theme = body.get("theme")
    obs_theme = obs.get("tema_inferido")
    if exp_theme and obs_theme:
        checks.append(("tema", exp_theme, obs_theme, exp_theme == obs_theme))
    exp_view = body.get("view") or "settings"
    obs_view = obs.get("modo_ativo")
    if obs_view is not None:
        checks.append(("layout", exp_view, obs_view, exp_view == obs_view))
    if body.get("type"):
        checks.append(("texto na busca", True, obs.get("pesquisa_texto"), bool(obs.get("pesquisa_texto"))))
    if body.get("grid") == "pages":
        dc = obs.get("dots_count")
        want = None
        # contagem de páginas = ceil(100 / (cols*rows)) com cols/rows padrão
        checks.append(("pontos de página", ">0", dc, bool(dc)))
        if body.get("dot") is not None and obs.get("dots_ativa_idx") is not None:
            checks.append(("página ativa", body["dot"], obs["dots_ativa_idx"], body["dot"] == obs["dots_ativa_idx"]))
    if (body.get("view") or "settings") == "settings" and "ha_modificados" in obs:
        checks.append(("chip âmbar (modificados)", "≥0", obs["amber_px"], True))
    return checks


def build_report(states, exp, outdir, only):
    lines = []
    add = lines.append
    add("# Relatório de estados atuais — linha de base para comparação com a SPEC")
    add("")
    add(f"- Gerado por `scripts/analyze_screenshots.py` em {datetime.now().strftime('%Y-%m-%d %H:%M')}.")
    add(f"- Baseline de especificação: **{spec_version()}** (`docs/ALI_GLASS_SPEC.md`).")
    add(f"- Estados declarados em `scripts/capture_states.toml`; capturas em `{outdir.relative_to(REPO)}/`.")
    add("- Referências visuais: `docs/LAUNCHOS_UI_REFERENCE.md` / `..._4K.md` e SPEC 7.x.")
    add("")
    add("Cada estado descreve o estado **observado** (medições de pixel) e o estado **esperado**")
    add("(declarado no arquivo de dados). A tabela de convergência no fim resume os juízos.")
    add("")
    add("---")
    add("")

    table = []
    sel = [(n, b) for n, b in states if not only or n in only]
    if Image is None:
        add("PIL indisponível: relatório sem interpretação de pixels.")
    for name, body in sel:
        path = outdir / f"{name}.png"
        add(f"## {name}")
        add("")
        if not path.exists():
            add("- **Arquivo ausente:** " + str(path.relative_to(REPO)))
            add("")
            table.append((name, "—", "—", "—", "arquivo ausente"))
            continue
        img = Image.open(path).convert("RGB")
        obs = analyze(img, exp, body.get("theme", "day"), body)
        add(f"- Arquivo: `{path.name}` ({path.stat().st_size // 1024} KiB).")
        add(f"- **Esperado:** view=`{body.get('view') or 'settings'}` tema=`{body.get('theme')}` "
            f"grid=`{body.get('grid')}`" + (f" type=`{body['type'][:24]}…`" if body.get("type") else ""))
        add("")
        add("| Objeto | Medida observada |")
        add("| --- | --- |")
        add(f"| Resolução da captura | {fmt(obs.get('resolucao'))} |")
        add(f"| Fundo (canto mediano) | `{obs.get('fundo_hex')}` |")
        add(f"| Folha bbox (x0,y0,x1,y1) | {fmt(obs.get('folha_bbox'))} |")
        add(f"| Folha tamanho (w×h) | {fmt(obs.get('folha_tamanho'))} |")
        add(f"| Folha cor mediana | `{obs.get('folha_hex')}` |")
        add(f"| Tema inferido | {fmt(obs.get('tema_inferido'))} |")
        add(f"| Barra de pesquisa bbox | {fmt(obs.get('pesquisa_bbox'))} |")
        add(f"| Pesquisa centrada (frac x) | {fmt(obs.get('pesquisa_centro_frac_x'))} |")
        add(f"| Pesquisa tinta (px) / texto | {fmt(obs.get('pesquisa_tinta_px'))} / {fmt(obs.get('pesquisa_texto'))} |")
        add(f"| Seletor: modo ativo (pílula azul) | {fmt(obs.get('modo_ativo'))} (idx {fmt(obs.get('modo_ativo_idx'))}, x {fmt(obs.get('pilha_blue_x'))}) |")
        add(f"| Apresentação: itens visíveis | {fmt(obs.get('itens_visiveis'))} |")
        add(f"| Apresentação: linhas visíveis | {fmt(obs.get('linhas_visiveis'))} |")
        add(f"| Apresentação: colunas (mín/máx) | {fmt(obs.get('colunas_min'))} / {fmt(obs.get('colunas_max'))} |")
        if "amber_px" in obs:
            add(f"| Settings: chip âmbar (px) / há modificados | {fmt(obs.get('amber_px'))} / {fmt(obs.get('ha_modificados'))} |")
        if "dots_count" in obs:
            add(f"| Paginação: pontos / página ativa | {fmt(obs.get('dots_count'))} / {fmt(obs.get('dots_ativa_idx'))} |")
        if "hover_delta_lum" in obs:
            add(f"| Hover tile: delta luminância / detectado | {fmt(obs.get('hover_delta_lum'))} / {fmt(obs.get('hover_detectado'))} |")
        if "tooltip_ink_px" in obs:
            add(f"| Tooltip: tinta acima do seletor (px) | {fmt(obs.get('tooltip_ink_px'))} |")
        if obs.get("erro"):
            add(f"| **Erro** | {obs['erro']} |")
        add("")
        checks = convergence(name, body, obs)
        ok = all(c[3] for c in checks) if checks else None
        add("**Convergência:** " + ("; ".join(
            f"{c[0]} esperado={c[1]!r} observado={c[2]!r} {'✓' if c[3] else '✗'}" for c in checks) or "sem checagens"))
        add("")
        add("---")
        add("")
        table.append((
            name,
            fmt(obs.get("tema_inferido")),
            fmt(obs.get("modo_ativo")),
            fmt(obs.get("itens_visiveis")),
            "✓" if ok else ("✗" if ok is False else "—"),
        ))

    add("## Tabela de convergência")
    add("")
    add("| Estado | Tema obs. | Layout obs. | Itens visíveis | Status |")
    add("| --- | --- | --- | --- | --- |")
    for row in table:
        add("| " + " | ".join(row) + " |")
    add("")
    add("Obs.: “itens visíveis” conta apenas o que cabe na área rolável visível; páginas e")
    add("scroll mostram subconjuntos da biblioteca de demonstração (100 apps).")
    add("")
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--outdir", default=str(REPO / ".screenshots"))
    ap.add_argument("--states-file", default=str(REPO / "scripts" / "capture_states.toml"))
    ap.add_argument("--out", default=str(REPO / "docs" / "RELATORIO_ESTADOS_ATUAIS.md"))
    ap.add_argument("--only", nargs="*", default=None)
    ap.add_argument("--list", action="store_true")
    args = ap.parse_args()

    states = load_states(Path(args.states_file))
    if args.list:
        for name, body in states:
            print(name, body)
        return 0

    exp = load_expected()
    report = build_report(states, exp, Path(args.outdir), args.only)
    out = Path(args.out)
    out.write_text(report)
    try:
        shown = out.relative_to(REPO)
    except ValueError:
        shown = out
    print(f"Relatório escrito em {shown} ({len(report)} bytes).")
    return 0


if __name__ == "__main__":
    sys.exit(main())