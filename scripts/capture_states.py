#!/usr/bin/env python3
"""Captura screenshots de todos os estados do Ali Glass no Hyprland.

Os estados NÃO vivem mais no código: são dados em `scripts/capture_states.toml`
(TOML — comentários nativos, stdlib `tomllib`, o mesmo formato de config/ do
projeto). Para adicionar um estado, crie um bloco `[states."nn_nome"]` no
arquivo de dados; o schema completo está comentado no cabeçalho dele. Use
`--states-file` para apontar outro arquivo.

Aprende/complementa os scripts de captura usados manualmente nas sessões
anteriores (ver docs/53_PROJECT_STATUS.md). Regras embutidas:

  * SEMPRE avisa (notify-send) e espera antes de tomar controle da interface
    (--notify-wait, padrão 5 s; --notify-each repete o aviso por estado).
  * Cada ação usa timeout curto (--action-timeout, padrão 8 s).
  * O app é SEMPRE fechado após cada estado (Esc -> SIGTERM -> SIGKILL) e a
    saída é verificada.
  * O estado do usuário NUNCA é tocado: config/state rodam em um sandbox
    temporário (XDG_CONFIG_HOME/XDG_STATE_HOME) com o socket Wayland
    simulinkado para dentro, então o lock de instância única do usuário não
    é apagado e seu config.toml/state.toml ficam intactos.
  * Se já existe uma instância do ali-glass rodando, o script recusa iniciar
    (não mata processos do usuário).
  * 1 coluna: min_card_width_fallback_fraction 0.6 (o EDID deste monitor está
    vazio, então o limite físico por polegadas não dispara; o fallback de
    fração da tela é o caminho ativo — SPEC 7.2).
  * Rolagem de mouse NÃO é entregue ao overlay via ydotool (0 eventos em
    testes ao vivo): a paginação usa cliques calibrados nos pontos do
    indicador, cujas posições são derivadas da geometria da folha e
    confirmadas por varredura de pixels (Pillow, se disponível).
  * O espaço absoluto do ydotool não é a resolução lógica: é calibrado em
    runtime com dois pontos lidos via `hyprctl cursorpos` (ajuste linear).
    A assinatura do Hyprland é descoberta em /run/user/<uid>/hypr/.

Uso:
  python3 scripts/capture_states.py --list
  python3 scripts/capture_states.py --dry-run
  python3 scripts/capture_states.py --probe              # calibra ponteiro
  python3 scripts/capture_states.py                      # captura tudo
  python3 scripts/capture_states.py --only 01_icons_day,13_icons_pages_p2
  python3 scripts/capture_states.py --states-file outro.toml
"""

from __future__ import annotations

import warnings

warnings.filterwarnings("ignore", category=DeprecationWarning)

import argparse
import glob
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT_OUTDIR = REPO / ".screenshots"
BINARY = REPO / "target" / "release" / "ali-glass"
APP_PROC_NAME = "ali-glass"

# evdev keycodes (ydotool usa keycodes evdev, NÃO xkeysym).
KEY_ESC = 1
KEY_DIGITS = {str(i): 1 + i for i in range(10)}  # "1"->2 ... "0"->11
KEY_COMMA = 51
KEY_LEFTALT = 56
KEY_LEFTCTRL = 29

DEMO_APP_COUNT = 100  # DEMO_DEFS em src/ui.rs


# ---------------------------------------------------------------------------
# Arquivo de dados dos estados (scripts/capture_states.toml)
# ---------------------------------------------------------------------------
STATES_FILE_DEFAULT = Path(__file__).resolve().parent / "capture_states.toml"
KEY_ORDER = ("view", "theme", "grid", "type", "hover_tile", "dots_hover",
             "dot", "tooltip", "override")
VALID_VIEWS = {"icons", "cards", "list", ""}
VALID_THEMES = {"day", "night"}
VALID_GRIDS = {"scroll", "pages"}


def _die(msg: str):
    print(msg, file=sys.stderr)
    raise SystemExit(2)


def load_states(path: Path) -> dict:
    """Lê e valida o arquivo de dados de estados (TOML).

    Schema (documentado no cabeçalho do arquivo): [values] com literais
    nomeados (referenciados como "$nome"); [states.<nome>] com um bloco por
    screenshot. Campos desconhecidos e valores fora do schema são erro explícito
    (falha cedo; nunca um estado silenciosamente diferente do pretendido).
    Retorna os estados na ordem do arquivo, com chaves normalizadas em
    KEY_ORDER (saída de --list/--dry-run estável).
    """
    try:
        with open(path, "rb") as f:
            data = tomllib.load(f)
    except FileNotFoundError:
        _die(f"arquivo de dados de estados não encontrado: {path}")
    except tomllib.TOMLDecodeError as e:
        _die(f"TOML inválido em {path}: {e}")
    values = data.get("values") or {}
    raw = data.get("states") or {}
    if not raw:
        _die(f"sem nenhum bloco [states.*] em {path}")

    def resolve(v, where):
        if isinstance(v, str) and v.startswith("$"):
            name = v[1:]
            if not isinstance(values.get(name), str):
                _die(f"{where}: referência '{v}' não existe em [values] (string)")
            return values[name]
        return v

    states: dict[str, dict] = {}
    for name, entry in raw.items():
        where = f"estado '{name}'"
        if not isinstance(entry, dict):
            _die(f"{where}: esperado um bloco [states.{name}]")
        unknown = sorted(set(entry) - set(KEY_ORDER))
        if unknown:
            _die(f"{where}: campo(s) desconhecido(s) {unknown}; "
                 f"válidos: {', '.join(KEY_ORDER)}")
        spec: dict = {}
        view = entry.get("view", "")
        if not isinstance(view, str) or view not in VALID_VIEWS:
            _die(f"{where}: view inválido {view!r} "
                 f"(válidos: icons, cards, list ou \"\")")
        spec["view"] = view or None  # "" => abre pelo clique na engrenagem
        theme = entry.get("theme")
        if not isinstance(theme, str) or theme not in VALID_THEMES:
            _die(f"{where}: theme obrigatório ({' | '.join(sorted(VALID_THEMES))})")
        spec["theme"] = theme
        grid = entry.get("grid")
        if not isinstance(grid, str) or grid not in VALID_GRIDS:
            _die(f"{where}: grid obrigatório ({' | '.join(sorted(VALID_GRIDS))})")
        spec["grid"] = grid
        if "type" in entry:
            t = resolve(entry["type"], where)
            if not isinstance(t, str):
                _die(f"{where}: type deve ser texto")
            spec["type"] = t
        for field in ("hover_tile", "dots_hover", "tooltip"):
            if field in entry:
                if not isinstance(entry[field], bool):
                    _die(f"{where}: {field} deve ser true/false")
                spec[field] = entry[field]
        if "dot" in entry:
            v = entry["dot"]
            if type(v) is not int or v < 0:
                _die(f"{where}: dot deve ser inteiro não negativo")
            spec["dot"] = v
        if "override" in entry:
            ovs = entry["override"]
            ok_rows = all(
                isinstance(r, list) and len(r) == 3
                and isinstance(r[0], str) and isinstance(r[1], str)
                and isinstance(r[2], (int, float, str)) and not isinstance(r[2], bool)
                for r in ovs) if isinstance(ovs, list) and ovs else False
            if not ok_rows:
                _die(f"{where}: override deve ser lista de [seção, chave, valor]")
            spec["override"] = [tuple(r) for r in ovs]
        states[name] = {k: spec[k] for k in KEY_ORDER if k in spec}
    return states


# ---------------------------------------------------------------------------
# Infraestrutura
# ---------------------------------------------------------------------------
def run(cmd, timeout=8.0, env=None, check=False):
    """Executa um comando com timeout curto; retorna CompletedProcess."""
    try:
        return subprocess.run(cmd, timeout=timeout, env=env,
                              capture_output=True, text=True, check=check)
    except subprocess.TimeoutExpired:
        class _TO:
            returncode = -1
            stdout = ""
            stderr = "timeout"
        return _TO()


def have(bin_name: str) -> bool:
    return shutil.which(bin_name) is not None


def discover_hyprland():
    """Descobre uid, socket Wayland e assinatura do Hyprland."""
    uid = os.getuid()
    runtime = Path(f"/run/user/{uid}")
    sig = os.environ.get("HYPRLAND_INSTANCE_SIGNATURE", "")
    if not sig:
        cands = sorted(runtime.glob("hypr/*"))
        if cands:
            sig = cands[0].name
    display = os.environ.get("WAYLAND_DISPLAY", "")
    if not display:
        socks = sorted(runtime.glob("wayland-*"))
        if socks:
            display = socks[0].name
    return uid, runtime, sig, display


def hypr_env(runtime: Path, sig: str, display: str) -> dict:
    env = os.environ.copy()
    env["XDG_RUNTIME_DIR"] = str(runtime)
    env["HYPRLAND_INSTANCE_SIGNATURE"] = sig
    env["WAYLAND_DISPLAY"] = display
    return env


def monitor_size(env: dict) -> tuple[int, int]:
    """Largura/altura lógicas do monitor focado via hyprctl monitors -j."""
    r = run(["hyprctl", "monitors", "-j"], timeout=6, env=env)
    try:
        monitors = json.loads(r.stdout)
        mon = next((m for m in monitors if m.get("focused")), monitors[0])
        return int(mon["width"]), int(mon["height"])
    except Exception:
        return 3840, 2160  # fallback: 4K UHD do projeto


def cursor_logical(env: dict) -> tuple[float, float] | None:
    r = run(["hyprctl", "cursorpos"], timeout=5, env=env)
    nums = re.findall(r"-?\d+(?:\.\d+)?", r.stdout or "")
    if len(nums) >= 2:
        return float(nums[0]), float(nums[1])
    return None


def calibrate_pointer(env: dict) -> tuple[float, float, float, float]:
    """Ajuste linear (mínimos quadrados) entre espaço absoluto do ydotool e lógica.

    Retorna (sx, ox, sy, oy): logical = s*absolute + o. O ajuste é validado
    com um ponto de leitura de volta; se o resíduo for grande (movimento do
    ponteiro durante a amostragem), amostra e ajusta de novo.
    """
    best = None
    for _attempt in range(2):
        samples = []
        for ax, ay in ((50, 50), (600, 450), (1200, 900), (300, 700)):
            run(["ydotool", "mousemove", "--absolute", str(ax), str(ay)], timeout=5, env=env)
            time.sleep(0.25)
            pos = cursor_logical(env)
            if pos:
                samples.append((ax, ay, pos[0], pos[1]))
        if len(samples) < 2:
            raise RuntimeError("falha ao calibrar ponteiro (hyprctl cursorpos vazio)")

        def fit(axis: int):
            xs = [s[axis] for s in samples]
            ys = [s[axis + 2] for s in samples]
            mx = sum(xs) / len(xs)
            my = sum(ys) / len(ys)
            num = sum((x - mx) * (y - my) for x, y in zip(xs, ys))
            den = sum((x - mx) ** 2 for x in xs) or 1.0
            s = num / den
            return s, my - s * mx

        sx, ox = fit(0)
        sy, oy = fit(1)
        if not (0.1 < sx < 10 and 0.1 < sy < 10):
            raise RuntimeError(f"calibração implausível: sx={sx:.3f} sy={sy:.3f}")
        best = (sx, ox, sy, oy)
        # Validação: move a um ponto lógico conhecido e lê de volta.
        tx, ty = 960.0, 540.0
        run(["ydotool", "mousemove", "--absolute", f"{(tx - ox) / sx:.1f}", f"{(ty - oy) / sy:.1f}"],
            timeout=5, env=env)
        time.sleep(0.25)
        pos = cursor_logical(env)
        if pos and max(abs(pos[0] - tx), abs(pos[1] - ty)) <= 4.0:
            return best
    if best is None:
        raise RuntimeError("falha ao calibrar ponteiro")
    return best


class Pointer:
    def __init__(self, env: dict, calib: tuple[float, float, float, float]):
        self.env = env
        self.sx, self.ox, self.sy, self.oy = calib

    def _abs(self, lx: float, ly: float) -> tuple[float, float]:
        return (lx - self.ox) / self.sx, (ly - self.oy) / self.sy

    def move(self, lx: float, ly: float):
        ax, ay = self._abs(lx, ly)
        run(["ydotool", "mousemove", "--absolute", f"{ax:.1f}", f"{ay:.1f}"],
            timeout=5, env=self.env)
        time.sleep(0.3)

    def click(self, lx: float, ly: float):
        self.move(lx, ly)
        run(["ydotool", "click", "0xC0"], timeout=5, env=self.env)
        time.sleep(0.3)


def key_chord(*keycodes: int, env: dict):
    """Pressiona e solta uma combinação (ordem: mods primeiro)."""
    args = ["ydotool", "key"]
    for k in keycodes:
        args += [f"{k}:1", f"{k}:0"]
    run(args, timeout=5, env=env)
    time.sleep(0.35)


# Keycodes evdev (US) para digitação determinística via `ydotool key`.
# `ydotool type --delay N texto` NÃO é usável aqui: a versão instalada
# interpola o valor do --delay dentro do texto digitado ("ma" → "m40ma"),
# invalidando os estados de busca. Teclas via keycode são exatas.
_KEYCODES = {
    "a": 30, "b": 48, "c": 46, "d": 32, "e": 18, "f": 33, "g": 34,
    "h": 35, "i": 23, "j": 36, "k": 37, "l": 38, "m": 50, "n": 49,
    "o": 24, "p": 25, "q": 16, "r": 19, "s": 31, "t": 20, "u": 22,
    "v": 47, "w": 17, "x": 45, "y": 21, "z": 44,
    "0": 11, "1": 2, "2": 3, "3": 4, "4": 5, "5": 6, "6": 7,
    "7": 8, "8": 9, "9": 10, " ": 57, ".": 60, ",": 51, "-": 12,
    "/": 53, "_": 12, "+": 13, "=": 13,
}


def type_text(text: str, env: dict):
    """Digita texto caractere a caractere via keycodes (maiúsculas com shift)."""
    for ch in text:
        code = _KEYCODES.get(ch)
        if code is None:
            raise RuntimeError(f"type_text: caractere não mapeado: {ch!r}")
        up = ch.isupper()
        if up:
            run(["ydotool", "key", "42:1", f"{code}:1", "42:0", f"{code}:0"], timeout=5, env=env)
        else:
            run(["ydotool", "key", f"{code}:1", f"{code}:0"], timeout=5, env=env)
        time.sleep(0.03)
    time.sleep(0.5)


def notify(title: str, body: str):
    run(["notify-send", "-u", "critical", title, body], timeout=5)


# ---------------------------------------------------------------------------
# Sandbox de config/state (não toca nos arquivos do usuário)
# ---------------------------------------------------------------------------
def build_sandbox(root: Path, sig: str, display: str, runtime: Path) -> dict:
    cfg = root / "config"
    state = root / "state"
    rt = root / "runtime"
    for d in (cfg, state, rt):
        d.mkdir(parents=True, exist_ok=True)
        # O app exige XDG_RUNTIME_DIR privado (0700); mktemp já garante no root,
        # mas os subdiretórios nascem 0755 com umask 022.
        os.chmod(d, 0o700)
    os.chmod(root, 0o700)
    # Socket Wayland simulinkado: o cliente encontra o compositor, mas o lock
    # de instância única do app fica no runtime temporário.
    for sock in runtime.glob("wayland-*"):
        link = rt / sock.name
        if not link.exists():
            os.symlink(sock, link)
    # Config: SEMPRE a config padrão do repositório (instrução do usuário,
    # 2027-01-01: "quando fazendo screenshots use sempre a config padrão para
    # observação"). A config do usuário nunca entra na captura.
    # O app lê `$XDG_CONFIG_HOME/ali-glass/config.toml` (config.rs), então os
    # arquivos vão no subdiretório `ali-glass`, não na raiz do sandbox.
    src = REPO / "config"
    app_cfg = cfg / "ali-glass"
    app_cfg.mkdir(parents=True, exist_ok=True)
    os.chmod(app_cfg, 0o700)
    for name in ("config.toml", "theme_day.toml", "theme_night.toml"):
        f = src / name
        if f.exists():
            shutil.copy2(f, app_cfg / name)
    env = os.environ.copy()
    env["XDG_CONFIG_HOME"] = str(cfg)
    env["XDG_STATE_HOME"] = str(state)
    env["XDG_RUNTIME_DIR"] = str(rt)
    env["HYPRLAND_INSTANCE_SIGNATURE"] = sig
    env["WAYLAND_DISPLAY"] = display
    return {"env": env, "cfg": app_cfg, "state_dir": state}


# A camada de sessão carrega SOMENTE o que o estado do teste exige
# (view, tema, grid_mode). Tamanhos de ícone e demais configs ficam com
# os defaults embutidos — regra do usuário (2027-01-01): captures sempre
# com a config padrão. Overrides antigos aqui mascaravam os defaults
# (STATUS 71) e faziam os chips de Settings mentirem.
STATE_TOML = """schema_version = 1

[interface]
{view_line}active_theme = "{theme}"
grid_mode = "{grid}"
"""


def write_state(state_dir: Path, spec: dict):
    # O app lê `$XDG_STATE_HOME/ali-glass/state.toml` (state.rs: state_dir()).
    app_dir = state_dir / "ali-glass"
    app_dir.mkdir(parents=True, exist_ok=True)
    os.chmod(app_dir, 0o700)
    view_line = "" if spec["view"] is None else f'last_view_mode = "{spec["view"]}"\n'
    (app_dir / "state.toml").write_text(
        STATE_TOML.format(view_line=view_line, theme=spec["theme"], grid=spec["grid"]))


def override_config_key(cfg: Path, section: str, key: str, value):
    """Substitui/insere uma chave TOML via texto (tomllib não escreve).

    Só casa cabeçalhos de seção REAIS (regex âncora de linha); se a seção não
    existir, acrescenta um bloco novo no fim do arquivo. Antes o split em
    "[seção]" casava também com exemplos comentados ("# [ui.settings]"),
    gravando a chave no nível raiz e invalidando o config inteiro (bug
    2027-01-01, estados 17-20 caindo no default embutido).
    """
    text = (cfg / "config.toml").read_text()
    rendered = f"{value}" if isinstance(value, str) else repr(float(value))
    head_pat = re.compile(rf"^[ \t]*\[{re.escape(section)}\][ \t]*$", re.M)
    m = head_pat.search(text)
    if m:
        start = m.end()
        nxt = re.search(r"^[ \t]*\[", text[start:], re.M)
        end = start + nxt.start() if nxt else len(text)
        lines, replaced = [], False
        for line in text[start:end].splitlines():
            if re.match(rf"\s*{re.escape(key)}\s*=", line):
                lines.append(f"{key} = {rendered}")
                replaced = True
            else:
                lines.append(line)
        if not replaced:
            lines.append(f"{key} = {rendered}")
        text = text[:start] + "\n".join(lines) + "\n" + text[end:]
    else:
        text = text.rstrip() + f"\n\n[{section}]\n{key} = {rendered}\n"
    (cfg / "config.toml").write_text(text)


# ---------------------------------------------------------------------------
# Geometria da folha e pontos do indicador (SPEC 4/7.2)
# ---------------------------------------------------------------------------
def sheet_geometry(w: int, h: int, cfg_path: Path) -> dict:
    """Geometria lógica da folha: 80% da tela (máx 3072x1728), centralizada."""
    import tomllib
    frac, max_w, max_h, pad_b = 0.80, 3072.0, 1728.0, 0.10
    try:
        with open(cfg_path, "rb") as f:
            lay = tomllib.load(f).get("layout", {})
        frac = float(lay.get("screen_fraction", frac))
        max_w = float(lay.get("max_width", max_w))
        max_h = float(lay.get("max_height", max_h))
        pad_b = float(lay.get("padding_bottom", pad_b))
    except Exception:
        pass
    sw = min(w * frac, max_w)
    sh = min(h * frac, max_h)
    top = (h - sh) / 2
    return {"w": sw, "h": sh, "left": (w - sw) / 2, "top": top,
            "bottom": top + sh, "pad_bottom": pad_b}


def dot_positions(w: int, h: int, geo: dict, count: int) -> list[tuple[float, float]]:
    """Centros previstos dos pontos do indicador (pitch 18 px, cápsula py8)."""
    y = geo["bottom"] - geo["pad_bottom"] * geo["h"] - 13.0
    cx = w / 2
    pitch = 18.0
    return [(cx + (i - (count - 1) / 2) * pitch, y) for i in range(count)]


def find_dot_centers(img_path: Path, predicted_y: float, cx: float,
                     count: int) -> list[tuple[float, float]]:
    """Centros medidos dos pontos do indicador (clusters escuros na banda)."""
    try:
        from PIL import Image
    except ImportError:
        return []
    try:
        im = Image.open(img_path).convert("L")
    except Exception:
        return []
    y0, y1 = max(0, int(predicted_y - 30)), min(im.height, int(predicted_y + 30))
    x0, x1 = max(0, int(cx - 240)), min(im.width, int(cx + 240))
    med = sorted(v for v in (im.getpixel((x, y)) for x in range(x0, x1, 7)
                             for y in range(y0, y1, 4)))[::1][0::2]
    thr = (med[len(med) // 2] if med else 128) - 40
    cols = [x for x in range(x0, x1)
            if sum(1 for y in range(y0, y1, 2) if im.getpixel((x, y)) < thr) >= 2]
    clusters: list[list[int]] = []
    for x in cols:
        if clusters and x - clusters[-1][-1] <= 8:
            clusters[-1].append(x)
        else:
            clusters.append([x])
    centers = []
    for c in clusters:
        xs = list(range(c[0], c[-1] + 1))
        mx = sum(xs) / len(xs)
        ys = [y for y in range(y0, y1)
              if any(im.getpixel((x, y)) < thr for x in xs[::4])]
        my = (min(ys) + max(ys)) / 2 if ys else predicted_y
        centers.append((float(mx), float(my)))
    return centers


def find_gear_center(img_path: Path, geo: dict,
                     theme: str = "day") -> tuple[float, float] | None:
    """Centro do botão da engrenagem no seletor de modo, medido da tela.

    Âncora estável: a pílula azul (#0A84FF) do botão de layout ativo é a única
    região azul saturada da linha do cabeçalho; a engrenagem é o último botão
    da linha (à direita da pílula quando Settings não é o layout ativo, ou a
    própria pílula quando é). Fallback: linha com mais pixels escuros da
    janela x. Best-effort: None sem Pillow ou sem achado.
    """
    try:
        from PIL import Image
    except ImportError:
        return None
    try:
        im = Image.open(img_path).convert("RGB")
    except Exception:
        return None
    # A janela x cobre o miolo direito da folha até a borda: o seletor de
    # modo fica encostado no padding direito da folha (cortar antes deixa a
    # engrenagem fora da janela e o clique cai no botão vizinho).
    right = geo["left"] + geo["w"]
    x0, x1 = max(0, int(right - 460)), min(im.width, int(right - 4))
    y_start = int(geo["top"] + geo["h"] * 0.04)
    y_end = min(im.height, int(geo["top"] + geo["h"] * 0.30))

    def is_blue(x: int, y: int) -> bool:
        r, g, b = im.getpixel((x, y))
        return b > 180 and 90 < g < 190 and r < 90

    night = theme == "night"

    def dark(x: int, y: int) -> bool:
        # Consciente do tema: no dia os glifos são escuros sobre a folha
        # clara; no noite a folha é escura e os glifos são claros — um
        # limiar fixo casaria o fundo inteiro no noite (bug 2027-01-01,
        # estado 08_settings_night).
        r, g, b = im.getpixel((x, y))
        if night:
            return (min(r, g, b) > 150
                    and max(r, g, b) - min(r, g, b) < 60)
        return r < 100 and g < 100 and b < 100

    # 1) Pílula azul do botão ativo: centroide da maior extensão horizontal.
    blue_cols: dict[int, int] = {}
    for y in range(y_start, y_end, 2):
        for x in range(x0, x1, 2):
            if is_blue(x, y):
                blue_cols[y] = blue_cols.get(y, 0) + 1
    pill_cx = pill_cy = None
    rows = [y for y, n in blue_cols.items() if n >= 4]
    if rows:
        pill_cy = sum(rows) // len(rows)
        xs = [x for y in rows for x in range(x0, x1)
              if is_blue(x, y)]
        if xs:
            pill_cx = (min(xs) + max(xs)) // 2

    # 2) Linha do cabeçalho: a da pílula, senão a mais escura da janela.
    if pill_cy is not None:
        best_y = pill_cy
    else:
        best_y, best_n = None, 0
        for y in range(y_start, y_end, 4):
            n = sum(1 for x in range(x0, x1, 2) if dark(x, y))
            if n > best_n:
                best_y, best_n = y, n
        if best_y is None or best_n == 0:
            return None
    y0, y1 = max(0, best_y - 30), min(im.height, best_y + 30)

    cols = [x for x in range(x0, x1)
            if sum(1 for y in range(y0, y1, 2) if dark(x, y)) >= 3]
    clusters: list[list[int]] = []
    for x in cols:
        if clusters and x - clusters[-1][-1] <= 6:
            clusters[-1].append(x)
        else:
            clusters.append([x])
    if not clusters:
        return None
    # Engrenagem = último cluster escuro à direita da pílula; se não há
    # nenhum (Settings ativo, glifo claro sobre a pílula), usa a pílula.
    c = None
    if pill_cx is not None:
        for cl in clusters:
            if cl[0] > pill_cx + 10:
                c = cl
        if c is None and pill_cx is not None:
            return float(pill_cx), float(pill_cy)
    if c is None:
        c = clusters[-1]
    cx = (c[0] + c[-1]) // 2
    ys = [y for y in range(y0, y1)
          if any(dark(x, y) for x in (cx - 8, cx, cx + 8))]
    cy = (min(ys) + max(ys)) // 2 if ys else best_y
    if os.environ.get("ALI_CAPTURE_DEBUG"):
        print(f"  [dbg] pill=({pill_cx},{pill_cy}) clusters="
              f"{[(cl[0], cl[-1]) for cl in clusters]} -> gear=({cx},{cy})")
    return float(cx), float(cy)


def find_search_center(img_path: Path, geo: dict, theme: str = "day"):
    """Centro da pílula de busca, medido da tela (texto placeholder).

    O campo de pesquisa precisa de um clique no centro para receber o foco
    de teclado antes de digitar (sem o clique, as teclas não chegavam ao
    overlay neste contexto — bug 2027-01-01). Janela x entre o título e o
    seletor de modo; pixel "de texto" conforme o tema.
    """
    try:
        from PIL import Image
    except ImportError:
        return None
    try:
        im = Image.open(img_path).convert("RGB")
    except Exception:
        return None
    night = theme == "night"
    x0, x1 = int(geo["left"] + geo["w"] * 0.20), int(geo["left"] + geo["w"] * 0.80)
    # Janela y restrita à linha do cabeçalho (pílula): janelas maiores
    # capturavam texto de outras linhas e deslocavam o centro do clique
    # (bug 2027-01-01, clique caía abaixo da pílula).
    y0, y1 = int(geo["top"] + geo["h"] * 0.04), int(geo["top"] + geo["h"] * 0.17)
    xs, ys = [], []
    for y in range(y0, y1, 2):
        for x in range(x0, x1, 2):
            r, g, b = im.getpixel((x, y))
            if night:
                ok = (min(r, g, b) > 140
                      and max(r, g, b) - min(r, g, b) < 60)
            else:
                ok = 80 < r < 190 and abs(r - g) < 30 and abs(g - b) < 30
            if ok:
                xs.append(x)
                ys.append(y)
    if len(xs) < 30:
        if os.environ.get("ALI_CAPTURE_DEBUG"):
            print(f"  [dbg] busca: sem texto ({len(xs)} px), fallback")
        return (geo["left"] + geo["w"] / 2, geo["top"] + geo["h"] * 0.10)
    if os.environ.get("ALI_CAPTURE_DEBUG"):
        print(f"  [dbg] busca bbox x[{min(xs)},{max(xs)}] y[{min(ys)},{max(ys)}] n={len(xs)}")
    return ((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2)


def is_active_blue(img_path: Path, pt: tuple[float, float]) -> bool:
    """True se a pílula azul de seleção (#0A84FF) cobre o ponto pt.

    O centro do botão ativo é coberto pelo glifo (claro quando ativo), então
    a amostragem varre a banda horizontal da pílula (~54px) e exige alguns
    pixels azuis nas bordas.
    """
    try:
        from PIL import Image
    except ImportError:
        return False
    try:
        im = Image.open(img_path).convert("RGB")
    except Exception:
        return False
    cx, cy = int(pt[0]), int(pt[1])
    hits = 0
    for x in range(max(0, cx - 26), min(im.width, cx + 27), 2):
        r, g, b = im.getpixel((x, max(0, min(im.height - 1, cy))))
        if b > 180 and 90 < g < 190 and r < 90:
            hits += 1
    return hits >= 4


def scan_dot_row(img_path: Path, predicted: tuple[float, float], band: int = 55,
                 half_w: int = 180) -> tuple[float, float] | None:
    """Refina y do indicador varrendo a linha de pontos mais 'escuro/claro'.

    Best-effort: retorna None sem Pillow ou sem achado consistente.
    """
    try:
        from PIL import Image
    except ImportError:
        return None
    try:
        im = Image.open(img_path).convert("L")
    except Exception:
        return None
    px, py = predicted
    x0, x1 = max(0, int(px - half_w)), min(im.width, int(px + half_w))
    best_y, best_score = None, 0
    for y in range(max(0, int(py - band)), min(im.height, int(py + band))):
        row = list(im.crop((x0, y, x1, y + 1)).getdata())
        med = sorted(row)[len(row) // 2]
        score = sum(1 for v in row if abs(v - med) > 35)
        if score > best_score:
            best_score, best_y = score, y
    if best_y is not None and best_score >= 3:
        return px, float(best_y)
    return None


# ---------------------------------------------------------------------------
# Ciclo de vida do app
# ---------------------------------------------------------------------------
def close_app(proc: subprocess.Popen, env: dict, timeout: float = 6.0):
    """Esc -> verificação -> SIGTERM -> SIGKILL; garante processo morto."""
    key_chord(KEY_ESC, env=env)
    deadline = time.time() + 3.0
    while time.time() < deadline and proc.poll() is None:
        time.sleep(0.25)
    if proc.poll() is None:
        proc.terminate()
        try:
            proc.wait(timeout=2.5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=2.5)
    # Verificação final por nome (cobre processos residuais da execução).
    deadline = time.time() + timeout - 3.0
    while time.time() < deadline:
        r = run(["pgrep", "-x", APP_PROC_NAME], timeout=3)
        if r.returncode != 0:
            return True
        time.sleep(0.4)
    return run(["pgrep", "-x", APP_PROC_NAME], timeout=3).returncode != 0


def grim_shot(out: Path, env: dict, timeout: float = 12.0) -> bool:
    out.parent.mkdir(parents=True, exist_ok=True)
    r = run(["grim", str(out)], timeout=timeout, env=env)
    return r.returncode == 0 and out.exists() and out.stat().st_size > 1000


# ---------------------------------------------------------------------------
# Captura de um estado
# ---------------------------------------------------------------------------
def capture_state(name: str, spec: dict, args, ctx: dict) -> tuple[bool, str]:
    sandbox, pointer, screen = ctx["sandbox"], ctx["pointer"], ctx["screen"]
    env = sandbox["env"]  # grim/app: XDG do sandbox (soquetes wayland linkados)
    hy = ctx["hy_env"]  # ydotool/teclado: XDG real (soquete do ydotoold/hyprctl)
    w, h = screen
    out = args.outdir / f"{name}.png"
    log_dir = args.outdir / "logs"
    log_dir.mkdir(parents=True, exist_ok=True)
    log = log_dir / f"{name}.log"

    # 1. Estado na sessão (state.toml do sandbox) + override de config.
    write_state(sandbox["state_dir"], spec)
    if spec.get("override"):
        ovs = spec["override"]
        if isinstance(ovs, tuple):
            ovs = [ovs]
        try:
            for sec, key, val in ovs:
                override_config_key(sandbox["cfg"], sec, key, val)
        except RuntimeError as e:
            return False, f"override falhou: {e}"

    # 2. Lança o app (sandbox) e espera renderizar.
    with open(log, "wb") as lf:
        proc = subprocess.Popen([str(args.binary)], stdout=lf, stderr=lf, env=env)
    try:
        # Falha rápida se o app morrer na inicialização (ex.: ambiente inválido).
        time.sleep(0.8)
        if proc.poll() is not None:
            tail = log.read_text(errors="ignore")[-300:] if log.exists() else ""
            return False, f"app saiu cedo (exit {proc.returncode}): {tail!r}"
        # Espera sempre a animação de entrada terminar (fade 750ms + delay
        # 250ms + crescimento 500ms); o cliente aparece no Hyprland antes.
        time.sleep(args.settle)
        if args.notify_each:
            notify("Ali Glass — captura", f"Estado {name}: ações em {args.action_timeout:.0f}s")
            time.sleep(1.0)

        # 3. Ações do estado.
        if spec["view"] is None:
            # Settings nunca vale como last_view_mode na inicialização (SPEC
            # 3.22) e o atalho Alt+4 não chega ao overlay neste contexto
            # (sem foco de teclado); o clique de ponteiro chega (prova: os
            # pontos do indicador). O centro da engrenagem é medido da tela
            # (cluster escuro mais à direita do seletor) e o clique é
            # confirmado pela pílula azul no pós-shot; uma nova medição em
            # caso de erro.
            geo = sheet_geometry(w, h, sandbox["cfg"] / "config.toml")
            pre = sandbox["root"] / f"{name}_pre.png"
            for attempt in range(3):
                if not grim_shot(pre, env):
                    break
                gear = find_gear_center(pre, geo, spec["theme"])
                if gear is None:
                    break
                if os.environ.get("ALI_CAPTURE_DEBUG"):
                    print(f"  [dbg] click gear em {gear}")
                pointer.click(gear[0], gear[1])
                time.sleep(0.6)
                post = sandbox["root"] / f"{name}_post.png"
                if grim_shot(post, env) and is_active_blue(post, gear):
                    break
            time.sleep(0.2)
        if spec.get("type"):
            # Clique no centro da pílula primeiro: sem pointer-enter o overlay
            # não recebia o teclado e a digitação não chegava ao campo
            # (bug 2027-01-01; estados 09-11/18-19).
            geo = sheet_geometry(w, h, sandbox["cfg"] / "config.toml")
            pre = sandbox["root"] / f"{name}_pre.png"
            if grim_shot(pre, env):
                c = find_search_center(pre, geo, spec["theme"])
                if c:
                    if os.environ.get("ALI_CAPTURE_DEBUG"):
                        print(f"  [dbg] click busca em {c}")
                    pointer.click(c[0], c[1])
                    time.sleep(0.4)
            type_text(spec["type"], env=hy)
        if spec.get("hover_tile"):
            pointer.move(w / 2, h * 0.55)
            time.sleep(0.8)  # espera o frame de hover
        if spec.get("dots_hover") or spec.get("dot") is not None:
            geo = sheet_geometry(w, h, sandbox["cfg"] / "config.toml")
            pages = max(1, -(-DEMO_APP_COUNT // (8 * 5)))  # cols*rows do config
            dots = dot_positions(w, h, geo, pages)
            if spec.get("dots_hover"):
                dx, dy = dots[0]
                pointer.move(dx, dy)
                time.sleep(0.8)  # espera o frame de hover (cápsula UI-04)
            else:
                idx = min(spec["dot"], pages - 1)
                note = ""
                for attempt in range(2):
                    # Centros medidos da tela; sem medição, posições previstas
                    # com y refinado por varredura.
                    tmp = sandbox["root"] / f"{name}_pre.png"
                    centers = []
                    if grim_shot(tmp, env):
                        refined = scan_dot_row(tmp, dots[idx])
                        if refined:
                            dots = [(dx, refined[1]) for dx, _ in dots]
                        centers = find_dot_centers(tmp, dots[0][1], w / 2, pages)
                    if len(centers) == pages:
                        dx, dy = centers[idx]
                    else:
                        dx, dy = dots[idx]
                    pointer.click(dx, dy)
                    time.sleep(0.8)
                    post = sandbox["root"] / f"{name}_post.png"
                    if grim_shot(post, env):
                        note = verify_page(post, idx, w, h, sandbox["cfg"], spec["theme"])
                        if "AVISO" not in note:
                            break
                _ = note
        if spec.get("tooltip"):
            # Seletor de modo: hover no centro medido da engrenagem.
            geo = sheet_geometry(w, h, sandbox["cfg"] / "config.toml")
            tmp = sandbox["root"] / f"{name}_pre.png"
            gear = find_gear_center(tmp, geo, spec["theme"]) if grim_shot(tmp, env) else None
            if os.environ.get("ALI_CAPTURE_DEBUG"):
                print(f"  [dbg] tooltip gear={gear}")
            if gear:
                pointer.move(gear[0], gear[1])
                time.sleep(0.8)  # espera o frame do balão (help_above)

        # 4. Captura final.
        if not grim_shot(out, env):
            tail = log.read_text(errors="ignore")[-300:] if log.exists() else ""
            result = (False, f"grim falhou (log: {tail!r})")
        else:
            # 5. Verificação de página (best-effort, Pillow).
            note = ""
            if spec.get("dot") is not None:
                note = verify_page(out, spec["dot"], w, h, sandbox["cfg"], spec["theme"])
            result = (True, note or "ok")
    finally:
        closed = close_app(proc, hy)
    if not closed:
        return False, "app não fechou após o estado"
    return result


def verify_page(img: Path, dot_index: int, w: int, h: int, cfg: Path,
                theme: str = "day") -> str:
    """Confere o ponto ativo por brilho: no tema dia o ponto ativo é o mais
    escuro (texto escuro sobre folha clara); no noite, o mais claro."""
    try:
        from PIL import Image
    except ImportError:
        return ""
    try:
        geo = sheet_geometry(w, h, cfg / "config.toml")
        pages = max(1, -(-DEMO_APP_COUNT // (8 * 5)))
        dots = dot_positions(w, h, geo, pages)
        im = Image.open(img).convert("L")
        xs = [int(dx) for dx, _ in dots]
        y = int(dots[0][1])
        vals = [im.getpixel((max(0, min(im.width - 1, x)), y)) for x in xs]
        target = vals[min(dot_index, len(vals) - 1)]
        others = [v for i, v in enumerate(vals) if i != min(dot_index, len(vals) - 1)]
        if others:
            if theme == "night":
                ok = target >= max(others)
            else:
                ok = target <= min(others)
            if ok:
                return f"página {dot_index + 1} confirmada (brilho alvo {target})"
        return f"AVISO: ponto {dot_index + 1} não parece ativo (brilhos {vals})"
    except Exception:
        return ""


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------
def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="lista os estados")
    ap.add_argument("--dry-run", action="store_true", help="mostra o plano, sem UI")
    ap.add_argument("--probe", action="store_true", help="calibra o ponteiro e sai")
    ap.add_argument("--only", help="estados separados por vírgula")
    ap.add_argument("--outdir", type=Path, default=DEFAULT_OUTDIR)
    ap.add_argument("--binary", type=Path, default=BINARY)
    ap.add_argument("--notify-wait", type=float, default=5.0,
                    help="espera após o notify-send inicial (s)")
    ap.add_argument("--notify-each", action="store_true",
                    help="repete o notify-send antes de cada estado")
    ap.add_argument("--settle", type=float, default=2.5,
                    help="espera após o cliente aparecer (animação de entrada)")
    ap.add_argument("--action-timeout", type=float, default=8.0,
                    help="timeout por ação (informativo; cada chamada já tem timeout)")
    ap.add_argument("--states-file", type=Path, default=STATES_FILE_DEFAULT,
                    help="arquivo de dados dos estados (TOML; "
                         "padrão: scripts/capture_states.toml)")
    args = ap.parse_args()

    states = load_states(args.states_file)
    names = list(states)
    if args.only:
        names = [n.strip() for n in args.only.split(",") if n.strip()]
        unknown = [n for n in names if n not in states]
        if unknown:
            print(f"estados desconhecidos: {unknown}", file=sys.stderr)
            return 2

    if args.list:
        for n in states:
            print(n)
        return 0

    if args.dry_run:
        for n in names:
            s = states[n]
            print(f"{n}: view={s['view']} theme={s['theme']} grid={s['grid']} "
                  f"{ {k: v for k, v in s.items() if k not in ('view','theme','grid')} or '' }")
        return 0

    # --- Verificações de ambiente (falha cedo, sem tocar na interface) ---
    for tool in ("ydotool", "hyprctl", "grim", "notify-send", "pgrep"):
        if not have(tool):
            print(f"ferramenta ausente: {tool}", file=sys.stderr)
            return 2
    if not args.binary.exists():
        print(f"binário ausente: {args.binary} (rode cargo build --release)", file=sys.stderr)
        return 2
    if run(["pgrep", "-x", APP_PROC_NAME], timeout=3).returncode == 0:
        print("já existe uma instância do ali-glass rodando; feche-a antes "
              "(o script não mata processos do usuário).", file=sys.stderr)
        return 2
    if run(["pgrep", "-f", "ydotoold"], timeout=3).returncode != 0:
        print("ydotoold não está rodando; inicie o daemon do ydotool.", file=sys.stderr)
        return 2

    uid, runtime, sig, display = discover_hyprland()
    if not sig or not display:
        print("não foi possível descobrir Hyprland (sig/wayland display)", file=sys.stderr)
        return 2
    hy_env = hypr_env(runtime, sig, display)
    w, h = monitor_size(hy_env)
    print(f"Hyprland: sig={sig[:12]}… display={display} monitor={w}x{h}")

    with tempfile.TemporaryDirectory(prefix="ali-glass-capture-") as td:
        root = Path(td)
        sandbox = build_sandbox(root, sig, display, runtime)
        sandbox["root"] = root
        try:
            calib = calibrate_pointer(hy_env)
        except RuntimeError as e:
            print(f"{e}", file=sys.stderr)
            return 2
        print(f"calibração do ponteiro: sx={calib[0]:.3f} sy={calib[2]:.3f} "
              f"ox={calib[1]:.1f} oy={calib[3]:.1f}")
        if args.probe:
            return 0
        pointer = Pointer(hy_env, calib)
        ctx = {"sandbox": sandbox, "pointer": pointer, "screen": (w, h),
               "hy_env": hy_env}

        # --- Protocolo: avisar e esperar antes de tomar controle ---
        est = len(names) * int(args.settle + 6)
        notify("Ali Glass — captura de estados",
               f"Vou tomar controle da interface por ~{est}s ({len(names)} estados). "
               f"Não interfira. Começando em {args.notify_wait:.0f}s.")
        print(f"avisado; aguardando {args.notify_wait:.0f}s antes de começar…")
        time.sleep(args.notify_wait)

        results = []
        for n in names:
            t0 = time.time()
            ok, note = capture_state(n, states[n], args, ctx)
            dt = time.time() - t0
            results.append((n, ok, note))
            print(f"[{'OK' if ok else 'FALHOU'}] {n} ({dt:.1f}s) {note}")

        notify("Ali Glass — captura concluída",
               f"{sum(1 for _, ok, _ in results if ok)}/{len(results)} estados capturados.")
        failed = [n for n, ok, _ in results if not ok]
        if failed:
            print("falhas: " + ", ".join(failed), file=sys.stderr)
            return 1
        print(f"todas as capturas em {args.outdir}")
        return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        sys.exit(130)