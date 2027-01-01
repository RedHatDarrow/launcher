# Status 29 — Ícones do seletor de modo com padding idêntico e centralização perfeita

**Data:** 2026-12-31
**Escopo:** código (`src/ui.rs`), SPEC 3.11 → 3.12, documentação.

## Implementação

A pedido do usuário: os quatro ícones do `ViewModeSwitch` (seletor de layout no
canto superior direito do cabeçalho) devem ter **a mesma borda/padding** e estar
**perfeitamente centralizados** nos seus botões.

### Causa do defeito

Os ícones de Ícones, Lista e Configurações eram glifos de texto (`txt` +
`ViewMode::glyph`). Glifos têm **métricas de fonte** (ascensão/descendência,
extensão de tinta por glifo), então cada glifo ocupava uma extensão óptica
diferente dentro do mesmo botão quadrado — padding percebido desigual e
centralização imperfeita. Só o ícone Cartões (primitivas em `cards_stack`)
preenchia a caixa de ponta a ponta.

### `src/ui.rs` — todos os ícones do seletor viraram primitivas

- `mode_icon(...)` agora dispatcha os **quatro** layouts para desenhos por
  primitivas `el()`, cada um preenchendo **exatamente** a caixa de conteúdo
  `icon_box × icon_box` nos dois eixos (sem folga de métricas de fonte):
  - **Ícones** — `icons_grid`: grade 2×2 de quadrados arredondados
    (`gap = icon_box × 0.12`, `side = (icon_box − gap)/2`, raio `side × 0.18`);
  - **Cartões** — `cards_stack` (inalterado, já aprovado pelo usuário): dois
    cartões arredondados empilhados, centralizados no eixo vertical;
  - **Lista** — `list_bars`: três barras horizontais de largura total
    (`gap = icon_box × 0.16`, `bar_h = (icon_box − 2×gap)/3`, raio `bar_h/2`);
  - **Configurações** — `settings_gear`: círculo com quatro dentes (N/S/L/O)
    (`tooth = icon_box × 0.14`, `d = icon_box − 2×tooth`; grade de fluxo 3×3 sem
    gap, células vazias como espaçadores transparentes).
- Geometria exata em todos os desenhos:
  `2×side + gap = icon_box` (grade), `icon_box` de largura (barras),
  `2×card_h + gap = icon_box` (cartões), `tooth + d + tooth = icon_box` (engrenagem).
- `ViewMode::glyph()` foi **removido** (código morto após a mudança — padrão do
  projeto: `cargo check` com 0 avisos).
- Inalterado: geometria dos botões (`button_side = icon_box + 2 ×
  padding_vertical`), pílula azul de seleção com inversão da cor do ícone,
  cores inativas, tooltip `.help(label).help_above()`, `on_press`, `row().gap`
  do seletor. Nenhum arquivo de configuração foi alterado.

## Verificação

Executado no checkout com a dependência `rune` fixada por `rev` já baixada
(`--offline`, sem acesso à rede):

- `cargo check --offline`: 0 erros, **0 avisos**.
- `cargo test --release --offline`: 40 passed, 0 failed.
- `cargo build --release --offline`: binário `target/release/ali-glass`
  recompilado.

## Pendências

- Confirmação visual no Hyprland do usuário (proporções dos novos desenhos de
  Ícones/Lista/Configurações não testadas no sandbox).