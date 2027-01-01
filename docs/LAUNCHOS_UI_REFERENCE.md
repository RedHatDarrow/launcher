# LaunchOS UI Reference — descrição qualificada para implementação (rev. 2)

> Documento descritivo derivado de re-inspeção completa de `assets/launchos_video.mp4`
> (1072 frames em `assets/prints/frame_00001.png` … `frame_01072.png`, 1920×1248, 30 fps),
> com medição pixel a pixel (PIL) dos frames-chave. O vídeo demonstra o app
> **LaunchOS 2.6.0-574** (macOS; instalador em `assets/LaunchOS-2.6.0-574.dmg`),
> referência de experiência do Ali Glass (ver `docs/ALI_GLASS_SPEC.md` §1.3).
>
> Objetivo: permitir que outra instância de IA implemente no Ali Glass as
> características observadas, **sem rever o vídeo**. Strings de UI em inglês
> **verbatim**. Medidas em pixels de um frame 1920×1248 (≈ 1 px lógico);
> `≈` quando estimado de crops ampliados.
>
> **⚠ AVISO — frames com zoom de screencast:** o vídeo alterna entre captura 1:1 e
> zoom digital (efeito de screencast). **Nunca meça geometria nos frames zoomados.**
> Frames ~1:1: `00016–00045`, `00064–00239`, `00262–00354`, `00400–00594`,
> `00700–00714`, `00726–00880` (parcial), `00940–01000`, `01049–01072`.
> Frames zoomados (fator ≈ 1.2–1.9×, usar só para *detalhe*, não para tamanho):
> `00046–00063` (dots), `00240–00260` (menu de pasta), `00355–00398` (menu de app),
> `00595–00620` (menu global), `00621–00690` (Settings General), `00881–00900`
> (App Icon), `01001–01048` (dock/tooltip).

## 0. Como ler este documento

- Componentes com ID `UI-xx`: descrição visual, geometria medida, cores amostradas,
  estados e interações + frames de referência.
- §1 linha do tempo refinada (por diffs inter-frame). §2–§13 componentes.
  §14 tokens de design consolidados. §15 notas de integração Ali Glass.
- O layout mock atual do Ali Glass (Icons/Cards/List/Settings) **não** deve ser
  apagado; isto descreve a apresentação "Launchpad" de referência.

## 1. Linha do tempo do vídeo (refinada por diffs inter-frame)

| Frames | Evento |
|---|---|
| 00001–00008 | Desktop macOS limpo (contexto) |
| 00009–00015 | Abertura fullscreen: ícones fade-in, dock sobe da base, scrim escurece, menu barsome some |
| 00016–00045 | Grid fullscreen estável (página 1, 7×5, 3 páginas); hover |
| 00046–00063 | (zoom) hover nos dots de paginação → cápsula de vidro atrás dos dots |
| 00064–00077 | Hover em ícones (scale sutil) |
| 00078–00176 | Criação de pasta por drag: arrastar app A e soltar **sobre** app B |
| 00177–00204 | Pasta "Untitled" criada; **Open** → barra horizontal de vidro; fechar |
| 00205–00239 | Grid de volta (transição crossfade) |
| 00240–00260 | (zoom) menu de contexto da **pasta**: Open / Rename / Move to › / Ungroup |
| 00261–00307 | Pasta no grid; Ungroup devolve apps ao grid |
| 00308–00344 | Reorganização/arraste de ícones no grid |
| 00345–00398 | Menu de contexto de **app** (00345 1:1; 00355–00398 zoom, hover "Hide") |
| 00399–00423 | Grid; navegação para página 2 |
| 00424–00448 | Página 2 (12 itens, 2 linhas); dots: 2º ativo |
| 00449–00475 | Multi-seleção (Cmd): badges "×" em Safari/Craft/CleanShot X; swipe |
| 00476–00517 | Diálogo "Move to Trash" (00477 1:1) |
| 00518–00572 | Finder abre em /Applications (fora do escopo) |
| 00528–00549 | **Menu do ícone LaunchOS no dock** (00540): lista de todos os apps |
| 00573–00594 | Finder fecha; volta ao launcher |
| 00595–00620 | (zoom) menu global do botão "…": Settings/Sort By/Display Mode/… |
| 00621–00690 | (zoom) Settings — aba **General** |
| 00691–00701 | Settings — aba Interface; seleção "Window" |
| 00702–00804 | **Modo Window**: launcher como painel de vidro flutuante; swipe interno |
| 00805–00880 | Settings — aba Interface em detalhe (00818 1:1) |
| 00881–00900 | (zoom) General rolada: App Icon (5 temas), Shortcuts |
| 00901–00965 | Volta ao Modo Full Screen; reorganização |
| 00966–01000 | Drag de ícone para o **dock** (Mission Control adicionado) |
| 01001–01048 | (zoom) hover no dock: magnificação + tooltip rosa "iPhone Mirroring" |
| 01049–01072 | Fechamento: fade-out do overlay, desktop de volta |

## 2. UI-01 — Backdrop, scrim e animações

Frames 1:1: `00011–00030` (abertura), `01049–01072` (fechamento), `00001` (desktop base).

- **Full Screen (padrão):** overlay cobre todo o output, **incluindo a menu bar**
  (no frame `00011` a menu bar ainda é visível durante o fade-in; em `00030` sumiu).
- **Scrim medido:** escurecimento ≈ **preto a ~30% de opacidade**, sem blur
  (wallpaper permanece nítido). Samples: wallpaper `(146,186,221)` → overlay
  `(100,124,160)`; `(231,156,205)` → `(167,104,146)`. Tratar como
  `rgba(0,0,10,0.30)` ± 0.05 (levíssima dominante azul vem do wallpaper).
- **Sem cartão/sheet:** grid, busca e dots flutuam direto sobre o scrim.
- **Abertura (≈ 0,4–0,5 s, frames 9–15 a 30 fps):**
  1. ícones do grid entram primeiro, **fade-in + scale-up de ~8%** simultâneo
     (sem stagger) — em `00010` estão a ~40% de opacidade e o scrim ainda claro;
  2. scrim escurece até o valor final;
  3. barra de busca entra por fade;
  4. **dock desliza para cima a partir da base** (em `00011` só a borda superior
     do dock aparece na base da tela);
  5. menu bar desaparece por fim.
- **Fechamento (`01049–01072`):** fade-out reverso; em `01060` só resta uma faixa
  do dock esmaecida na base; em `01072` desktop limpo.

## 3. UI-02 — Grid de ícones

Frames 1:1 medidos: `00030`, `00080` (página 1); `00424` (página 2); `00980`.

- Grade **colunas × linhas configurável**: vídeo mostra **7×5** (padrão) e
  **10×5** (definido em Settings → Interface → Icon Grid). Capacidade = C×R.
- **Ícone:** squircle (raio ≈ 23% do lado, estilo macOS), **102×102 px**, sem moldura.
- **Pitch horizontal (centro a centro): ≈ 246,5 px** (centros medidos:
  211, 458, 705, 952, 1201, 1444, 1687 para as 7 colunas da página 1).
- **Pitch vertical: ≈ 181 px** (topos das linhas de ícone: y = 168, 348, 530, 710, 891).
- **Geometria do bloco:** 7 colunas → centros de 211 a 1687, bloco centrado em
  x ≈ 950–960 (≈ centro da tela); primeira linha a **y = 168** do topo.
- **Label:** centralizado sob o ícone, **≈ 17–18 px, branco, semibold**, com sombra
  sutil; uma linha + ellipsis ("iPhone Mirrori…", "Find My" ← "Find My Mac").
  Baseline do label ≈ 25–30 px abaixo da base do ícone (banda de texto medida em
  y 294–304 para a linha 1).
- **Preenchimento:** linha a linha, esquerda→direita. Página 1 do vídeo (28 itens =
  25 apps + 3 pastas), ordem de `00080`:
  `App Store, Safari, Mail, Contacts, Calendar, Reminders, Notes / FaceTime, Messages,
  Maps, Find My, Photo Booth, Photos, Preview / Music, Podcasts, Videos, Clock,
  Voice Memos, Apps, Books / Calculator, Freeform, Phone, System Settings, Siri,
  Mission Control, iPhone Mirroring / Utilities, Other, Games`.
  Página 2 (`00424`, 12 itens):
  `AirPort Utility, Image Playground, Journal, Home, News, Passwords, Tips /
  Weather, Terminal, Safari, Craft, CleanShot X`.
- **Hover:** leve ampliação do ícone (≈ 3–6%, com sombra) — sutil (`00064–00077`, `00100`).
- **Pasta (ícone):** tile **azul-vidro** arredondado (mesmo footprint do app icon,
  raio levemente maior) contendo **mini-grid 2×2 (máx. 4)** com os ícones dos
  membros (cada mini-ícone ≈ 40–45% do tile, cantos ≈ 20%). Ex.: "Utilities",
  "Games", "Other" (`00080`, `00980`); pasta nova com conteúdo em formation
  (`00150`). Pasta vazia = tile azul liso.
- **Arrastar no grid:** reordena (layout "Custom" persiste); soltar **sobre** outro
  ícone cria pasta (§8).

## 4. UI-03 — Barra de busca

Frames 1:1: `00080` (medido), `00424`; zoom (detalhe): `00599`; window mode: `00776`.

- **Posição/tamanho (modos Full Screen e Window — topo, centrada):**
  **≈ 345×46 px**, pílula (raio = metade da altura), **topo a y ≈ 66**, centrada em
  x ≈ 960 (centro medido 978 ± 20 — tratar como centrada).
- **Fill:** azul translúcido medido `(44,108,165)` ≈ `#2C6CA5` sobre o scrim;
  borda interna sutil mais clara; tratar como material "vidro azul 55–65%".
- **Conteúdo (esq → dir):**
  1. lupa (loupe) branca ≈ 18 px, opacidade ≈ 85%, a ≈ 16 px da borda esquerda;
  2. placeholder **"Search Applications"** — branco ≈ 70%, ≈ 17 px, regular;
  3. à direita, dentro da pílula, botão circular **"…"** (3 pontos horizontais):
     círculo ≈ 28 px de diâmetro com anel (borda) branco ≈ 35%, abre o menu global (§10).
- **Digitação:** o vídeo não mostra resultados; filtrar o grid em tempo real é
  comportamento esperado (SPEC já define o campo).
- **No modo Window** a busca vira a linha de header da janela (§12): fundo claro,
  texto **escuro** (não branco).

## 5. UI-04 — Dots de paginação

Frames 1:1: `00080` (3 dots), `00424` (pág. 2 ativa); zoom (detalhe/hover): `00046`, `00060`.

- Centralizados em x ≈ 960, **y ≈ 1086** (≈ 87% da altura; ≈ 49 px acima do topo
  do dock).
- **Um dot por página.** Diâmetro ≈ **9,5 px**; pitch (centro a centro) ≈ **25,5 px**
  (centros medidos: 934, 960, 985).
- Dot **ativo**: branco sólido; **inativos**: branco ≈ 40%.
- **Hover sobre a região dos dots:** aparece uma **cápsula de vidro azul** atrás
  dos dots (≈ 72×26 px, raio total, borda clara sutil — visível só nos frames
  zoomados `00046`/`00060`, onde o cursor está sobre eles); o dot sob o cursor
  clareia.
- Mudam com a página durante o swipe horizontal (transição com motion blur).

## 6. UI-05 — Dock (LaunchOS)

Frames 1:1: `00080` (medido), `00424`, `00980`; zoom (tooltip): `01010`, `01029`; menu: `00540`.

- Dock **próprio do LaunchOS** (não o do macOS), fixo na base, **centrado**:
  medido em `00080`: **x 317→1605 (largura ≈ 1288), y 1135→1242 (altura ≈ 107)**,
  margem inferior ≈ 6 px; largura acompanha o conteúdo (ajusta ao adicionar/remover).
- **Cápsula** totalmente arredondada (raio ≈ 36–40 px), **vidro com gradiente
  horizontal**: esquerda azul vivo (sample `(5,151,241)` ≈ `#0597F1`) → direita
  rosa/menta (sample `(181,135,171)` ≈ `#B587AB`); faixa superior levemente mais
  escura (`(24,112,207)`); brilho interno sutil na borda. As cores reais variam com
  o wallpaper (vidro) — implementar como gradiente azul→rosa translúcido.
- **Ícones no dock:** ≈ 64 px (squircle), espaçados ≈ 12–14 px, padding lateral
  ≈ 28 px. Ordem inicial do vídeo: `Finder, LaunchOS, Safari, Mail, Maps, Photos,
  Calendar, Reminders, Notes, Music, App Store, System Settings | Downloads, Lixeira`.
- **Indicador de app em execução:** ponto escuro (≈ 5 px) ≈ 8 px abaixo de cada
  ícone rodando (visível sob Finder e LaunchOS em `00080`).
- **Separadores:** linha vertical fina clara, ≈ 40–50% da altura do dock, antes de
  **Downloads** (pasta azul com seta ▼) e no grupo final (**Lixeira/Trash**).
  Downloads e Trash são itens fixos.
- **Hover:** ícone **magnifica** (up-scaler suave) e surge **tooltip**: balão-pílula
  **rosa** (≈ `#E9A8DA`, opaco) com texto **escuro** (≈ `#222`, ≈ 15 px), raio ≈ 14,
  ponteira triangular voltada para o ícone (ex.: **"iPhone Mirroring"** em `01029`).
- **Drop alvo:** arrastar um app do grid até o dock o adiciona (em `00966–01000`
  Mission Control entra no dock; posição de inserção sob o cursor).
- **Menu do ícone LaunchOS no dock** (right-click, `00540`): menu vidro vertical com
  **lista de todos os apps** (mini-ícone ≈ 18 px + nome; pastas com chevron `›`),
  separador, **"Options ›"**, separador, **"Open"**. (Controlado por Settings →
  Appearance → "Dock Menu" = "All Apps".)
- **Hide Dock** (Settings → Interface) esconde o dock.
- No modo Window o dock permanece visível abaixo do painel.

## 7. UI-06 — Menu de contexto de app (right-click no ícone)

Frames: `00345` (1:1, medido), `00361`/`00385` (zoom, hover "Hide").

- **Painel:** vidro azul (fill medido `(65,110,169)` ≈ `#416EA9` translúcido),
  raio ≈ 12 px, sombra suave. Medido em `00345`: **≈ 207×285 px**, ancorado junto
  ao cursor (canto sup-esq do menu ≈ posição do cursor).
- **Itens (verbatim, na ordem):**
  1. **Open**
  2. **Show in Finder**
  3. **Add App to Dock**
  4. — separador —
  5. **Move to ›** (submenu)
  6. — separador —
  7. **Hide**
  8. **Get Info**
  9. **Rename**
  10. — separador —
  11. **Uninstall** — **cinza/desabilitado** para apps do sistema (`00345`, `00385`).
- Item em hover: **destaque azul vivo** (≈ `#0A84FF`, raio ≈ 6, largura total menos
  padding) com texto branco (`00385`, item "Hide").
- Tipografia: texto branco ≈ 14–15 px; altura de item ≈ 25–26 px; separadores:
  hairline branco ≈ 15% com margens ≈ 4 px.
- "Hide" remove o app do grid atual (posição persiste; voltou à página 2 depois).

## 8. UI-07 — Pastas (criar, renomear, abrir, ungroup)

Frames: criação `00078–00176`; aberta `00177–00204` (`00182` medido); menu `00240–00260`
(zoom); ungroup `00261–00307`.

- **Criação por drag:** soltar app A **sobre** app B cria pasta **"Untitled"** no
  slot de destino, contendo A e B (`00150` mostra o instante do drop; `00182` a
  pasta aberta).
- **Menu de contexto da pasta** (itens verbatim): **Open**, **Rename**,
  **Move to ›**, **Ungroup** (mesmo estilo do §7; 4 itens, sem separadores).
- **Rename:** o label vira campo de texto inline sobre o ícone, texto selecionado
  (highlight azul), Enter confirma.
- **Abrir (Open) — barra de pasta (frame `00182`, medido):**
  - grid esmaece (ghosts visíveis) e surge uma **barra horizontal de vidro
    navy** centrada: **≈ 1628×188 px**, **x 138→1766**, **y 524→712**
    (centro vertical ≈ 618 ≈ meio da tela), raio ≈ 36 px, fill medido
    `(56,73,124)` ≈ `#38497C` translúcido, borda sutil clara no topo;
  - **título da pasta** ("Untitled") **centralizado ACIMA da barra**: branco,
    semibold, **≈ 30 px**, baseline ≈ 55 px acima do topo da barra (`00182`:
    título em y ≈ 440–470, centrado em x ≈ 952);
  - conteúdo: ícones dos membros **≈ 85 px**, pitch ≈ 238 px, alinhados à
    esquerda com padding ≈ 60 px, labels brancos ≈ 15 px sob cada ícone;
  - fecha por clique fora / Esc, com crossfade de volta ao grid (`00205`).
- **Ungroup:** dissolve a pasta; apps voltam ao grid (ordem preservada).
- Drag para dentro/fora da barra adiciona/remove membros (padrão de pasta).

## 9. UI-08 — Multi-seleção e diálogo "Move to Trash"

Frames: badges `00455` (medido); diálogo `00477` (medido).

- **Ativação:** segurar **Cmd** (Settings → General → Shortcuts → Multi-Select =
  "Hold Cmd ⌘") e clicar adiciona à seleção.
- **Badge de seleção:** círculo **branco ≈ 85% opaco**, **≈ 30 px**, com "×"
  grafite (≈ 15 px), centralizado no **canto superior-esquerdo** do ícone
  (sobreposto à borda; `00455`).
- **Diálogo (frame `00477`, medido): ≈ 730×520 px**, x 595→1325, y 386→906,
  centralizado, **branco**, raio ≈ 15 px, sombra:
  - **Header (≈ 96 px):** app-icon em holder branco arredondado **64×64**
    (raio ≈ 14); título do app (ex. **"Safari"**) preto ≈ 22 px semibold;
    subtitle cinza ≈ 15 px **"Zero KB / Zero KB"**; hairline sob o header;
  - **Corpo:** spinner de loading central (raios cinza ≈ 40 px) — na implementação:
    detalhes do(s) app(s) selecionado(s);
  - **Footer (hairline acima):** à esquerda checkbox quadrado cinza ≈ 20 px
    (não marcado) + label **"All"** cinza ≈ 15 px; à direita botões:
    **Cancel** (fundo `#EDEDED`, texto ≈ `#333`, ≈ 96×34, raio ≈ 8) e
    **Move to Trash** (fundo azul claro `#5EA0F6` — **estado desabilitado**
    enquanto carrega; habilitado = accent `#0A84FF`, texto branco, ≈ 130×34);
  - Ação: move o(s) app(s) para a lixeira.

## 10. UI-09 — Menu global (botão "…")

Frame: `00599` (zoom ≈ 1,33× — medidas corrigidas).

- Abre do botão "…" da barra de busca, ancorado sob ele, alinhado à direita.
- Estilo: mesmo vidro azul dos menus de contexto; raio ≈ 12 px; sombra.
- **Medidas corrigidas: ≈ 340×400 px**; itens simples ≈ 34–38 px de altura;
  texto branco ≈ 17 px.
- **Itens (verbatim):**
  1. **Settings** — com **ícone de engrenagem** à esquerda do rótulo; atalho
     **"⌘ ,"** à direita em cinza;
  2. — separador —
  3. **Sort By** — com **sub-valor "Custom" em cinza ≈ 14 px ABAIXO do rótulo**
     (linha de duas alturas); chevron `›`;
  4. **Display Mode** — chevron `›`;
  5. **Browsing Style** — chevron `›`;
  6. — separador —
  7. **Reorganize Layout**;
  8. — separador —
  9. **Check for Updates**;
  10. — separador —
  11. **Restart**;
  12. **Quit** — atalho **"⌘ Q"** à direita.

## 11. UI-10 — Janela Settings

Frames 1:1: `00818` (medido); zoom (conteúdo): `00638`, `00671`, `00889`.

- **Janela:** **branca**, **≈ 522×790 px** (medido `00818`: x 699→1221, y 273→1060),
  raio ≈ 14 px, sombra, centralizada; **um único botão de fechar vermelho**
  (traffic light, ≈ 13 px) no canto sup-esquerdo. Abre por cima do launcher
  (grid/dock visíveis atrás, sem scrim extra).
- **Tab bar (≈ 115 px):** 5 abas equidistantes, **ícone (≈ 24 px) sobre rótulo
  (≈ 13 px)**: **General** (engrenagem) · **Interface** (flor/asterisco) ·
  **Apps** (retângulo arredondado) · **Advanced** (sliders) · **About** (ⓘ).
  **Aba ativa:** fundo cinza-azulado claro (≈ `#EEF2FB`, raio ≈ 10) + ícone e
  rótulo **azul** (`#0A84FF`); inativas: cinza. Hairline sob a tab bar.
- **Conteúdo:** padding ≈ 24 px; headers de seção em **bold ≈ 20 px** preto
  ("Launch", "Appearance", "Layout", "Background", "Shortcuts"); linhas agrupadas
  em **cards `#F5F5F7`** (raio ≈ 12, hairlines entre linhas), altura de linha
  ≈ 56 px, label ≈ 16–17 px preto, valor à direita ≈ 15 px cinza `#555`.
  Linha de valor com popup/stepper: texto + **chevrons ⌃⌄** em container claro
  arredondado.

### 11.1 Aba General (`00638`, `00889`)

- Seção **Launch**:
  - **Start at Login** — toggle iOS (≈ 44×26, azul ON);
  - **Hotkey** — botão-cápsula branco com borda **"Record Shortcut"** (gravação de
    atalho global);
  - **System F4 Key** — toggle (ON no vídeo);
  - **Trackpad** — popup com valor **"Pinch with 4 or 5 fingers"** (chevron ⌄);
  - **Hot Corner ⓘ** — popup com valor **"Top Left"** (chevrons ⌃⌄).
- Seção **Appearance**:
  - **Menu Bar Icon** — popup com glifo (o vídeo mostra um glifo ⌘-like; o ícone
    na menu bar do macOS é um quadrado roxo arredondado com glifo — `00011`);
  - **Dock Menu ⓘ** — popup, valor **"All Apps"**;
  - **App Icon ⓘ** — seletor com **5 mini-ícones (≈ 40 px, gap ≈ 10)**: grade
    4-pontos contorno preto; grade 4-pontos branca sobre azul; grade cinza;
    grade 4-pontos **colorida (ativa — dot azul ≈ 5 px abaixo)**; foguete escuro.
    Clicar troca o ícone do app (dock/menu bar) na hora.
- Seção **Shortcuts**:
  - **Multi-Select ⓘ** — popup, valor **"Hold Cmd ⌘"**.

### 11.2 Aba Interface (`00671`, `00818`)

- **Display Mode** — dois **thumbnails ≈ 175×100** (raio ≈ 10), label ≈ 13 px
  centralizado abaixo: **Full Screen** e **Window**; o ativo tem **borda azul
  ≈ 2–3 px** (mini-render do modo correspondente).
- **Hide Dock** — toggle (off no vídeo).
- Seção **Layout**:
  - **Sort By ⓘ** — popup, valor **"Custom"** (chevrons ⌃⌄);
  - **Browsing Style** — **radios**: **Paged** (selecionado, azul) / **Scroll**;
  - **Icon Grid** — stepper **"N × M"**: dois campos numéricos (≈ 40×30, branco,
    borda, raio ≈ 6) com chevrons, separados por "×" (vídeo: 7×5 → 10×5);
  - **Fill Empty Slots** — botão **"Reorganize"** (cápsula branca com borda) à
    direita + caption cinza ≈ 12 px: **"Moves apps forward to fill empty slots
    based on the current row and column layout."**
- **Hide Names** — toggle (off; esconde labels do grid).
- Seção **Background**: **Type** — radios **System Wallpaper** (selecionado) /
  **Glass Effect**.

## 12. UI-11 — Modo Window (painel flutuante)

Frames 1:1: `00740` (swipe interno), `00776` (estável, medido).

- O launcher vira um **painel de vidro flutuante** sobre o desktop (sem scrim,
  menu bar do macOS visível, dock visível abaixo):
  **≈ 878×844 px** medido em `00776` (x 338→1216, y 162→1006). No vídeo o painel
  está deslocado à esquerda (margem esq 338, dir 704) — o usuário pode
  posicionar; tratar como janela arrastável, default centrada,
  ≈ 46%×68% do output (SPEC §5: até ~80% com teto).
- **Aparência:** vidro **claro** azulado (fill medido `(101,167,236)` ≈ `#65A7EC`
  sobre o wallpaper, com blur de fundo), raio ≈ **30 px**, sombra suave.
- **Estrutura:**
  1. **Header (≈ 90 px):** lupa escura + **"Search Applications"** em texto
     **escuro (≈ `#333`, ≈ 24 px)** sobre o vidro claro (contraste invertido vs.
     fullscreen!); botão **"…"** circular (≈ 40 px, anel claro) à direita;
     hairline separadora sob o header;
  2. **Grid:** mesmas colunas do modo atual (7×5), clipado nas bordas do painel
     durante o swipe (ícones são cortados pela borda — `00740`);
  3. **Dots** na parte inferior, dentro do painel.
- Interações idênticas ao fullscreen (menus, drag, dock por fora).

## 13. UI-12 — Estados e persistência observados

- **Layout "Custom" persiste** (ordem manual sobrevive a reaberturas; após
  reorganizar, a página 1 muda de conteúdo — `00980`).
- **Dock persiste** (Mission Control adicionado por drag em `00966–01000`).
- Contagem de páginas acompanha o conteúdo (3 dots → 2 dots após reorganização).
- App roda como **menu-bar agent** no macOS (glifo roxo na menu bar); no Ali Glass
  o equivalente é toggle por atalho/IPC.
- Triggers de abertura observáveis nas Settings: hotkey global, tecla F4 do
  sistema, gesto do trackpad (pinch 4/5 dedos), hot corner (Top Left).

## 14. Tokens de design consolidados (frames 1920×1248, 1:1)

| Elemento | Valor medido |
|---|---|
| Scrim fullscreen | preto ≈ 30%, sem blur |
| Ícone do grid | 102×102 squircle (raio ≈ 23%) |
| Pitch coluna / linha | ≈ 246,5 px / ≈ 181 px |
| Grid | 7×5 padrão; bloco centrado; 1ª linha y=168 |
| Label do ícone | ≈ 17–18 px branco semibold, 1 linha + ellipsis |
| Barra de busca | ≈ 345×46 pílula, y≈66, centrada; fill `#2C6CA5`-ish vidro |
| Dots | ⌀ 9,5 px, pitch 25,5, y≈1086; ativo branco; hover: cápsula vidro ≈ 72×26 |
| Dock | 1288×107 cápsula, raio ≈ 38, base-6px; ícones ≈ 64; gradiente `#0597F1`→`#B587AB` |
| Tooltip dock | balão rosa `#E9A8DA`, texto escuro, raio 14, ponteira |
| Menu contexto app | ≈ 207×285, raio 12, fill `#416EA9`-ish vidro; item ≈ 25 px, texto 14–15 |
| Menu global | ≈ 340×400; item ≈ 36 px, texto ≈ 17; sub-valor cinza sob "Sort By" |
| Barra de pasta | ≈ 1628×188, raio 36, fill `#38497C`-ish; título 30 px centrado acima |
| Diálogo Trash | 730×520 branco raio 15; botão ativo `#0A84FF`, desabilitado `#5EA0F6`, Cancel `#EDEDED` |
| Settings | 522×790 branco raio 14; cards `#F5F5F7` raio 12; linha ≈ 56 px |
| Window mode | ≈ 878×844, raio 30, vidro claro `#65A7EC`-ish; header texto escuro |
| Highlight/hover menu | `#0A84FF` (accent macOS) |
| Badge multi-select | círculo branco 85%, ⌀ 30, "×" grafite |

Cores são **amostras de material translúcido** sobre o wallpaper — implementar como
materiais (tint + alpha + blur), não como hex fixos. Brancos de texto: 100%;
placeholder/sub-valores: 40–70%.

## 15. Notas de integração no Ali Glass (sugestões, não imposições)

- Encaixa como nova `Presentation` ("Launchpad") em `src/ui.rs` + camadas de
  `src/scene.rs`/`src/compositor.rs` (BackdropLayer já existe; FolderOverlayGroup
  previsto na SPEC §4.8).
- Chaves TOML sugeridas (convenções de `config/default.toml`): `[ui.launchpad]`
  (`grid_columns=7`, `grid_rows=5`, `icon_size`, `label_size`, `search_*`,
  `page_dots_*`), `[dock]` (`visible`, `height`, `tint_from`, `tint_to`,
  `show_downloads`, `show_trash`), `[folders]` (`enabled`, `default_name="Untitled"`,
  `max_thumbs=4`), `[hotkeys]` (`toggle`, `multi_select_modifier="Cmd"`).
- Pageamento: **Paged** = swipe horizontal + dots (demonstrado); **Scroll** =
  coluna contínua (campo reservado).
- Prioridade: UI-01/02/03/05 (shell) → UI-04/09 → UI-06/07 → UI-10 → UI-08/11.
- Textos de UI acima são **verbatim**; manter exatamente quando o idioma for inglês.

## 16. Regenerar os frames (se necessário)

```bash
ffmpeg -i assets/launchos_video.mp4 -fps_mode passthrough -start_number 1 assets/prints/frame_%05d.png
```