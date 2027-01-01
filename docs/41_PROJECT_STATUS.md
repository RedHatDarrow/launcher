# Status 41 — Grade de aplicativos ao estilo LaunchOS (rolagem + páginas)

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.24.

## O que mudou

A pedido do usuário: a grade de aplicativos do layout **Ícones** passa a ter a
**mesma distribuição do LaunchOS** — grade fixa de colunas × linhas com o tamanho
do ícone derivado da área disponível, grade centralizada e limitada por uma
largura máxima — e o **estilo de transbordo** é selecionável entre **rolagem**
contínua e **páginas fixas** (Launchpad) com indicador de páginas. As tecnologias
já em uso (Rust + Rune + Linux/Wayland + XDG Desktop) são mantidas. O
fundo/backdrop e a folha/foreground permanecem inalterados.

## Engenharia reversa (LaunchOS)

Do app de referência em `assets/` (strings do binário + símbolos SwiftUI +
página de recursos `launchosapp.com`):

- Grade fixa de **colunas × linhas por página**; presets suportados
  `grid7x5 … grid10x6` (7–10 colunas × 5–6 linhas); grades não suportadas são
  ajustadas.
- Lê `springboard-columns` / `springboard-rows` do Launchpad do macOS.
- Implementado sobre `LazyVGrid` + `GridItem(columns:, columnSize:)`.
- **Tamanho do ícone calculado automaticamente** a partir da área visível, do
  número de itens da grade e da ocupação do Dock.
- **Largura máxima da grade** ("mantém o layout de não ficar largo demais em
  telas grandes").
- **Paginado**: `_rowsPerPage`, `_columnsPerPage`, `currentPage`,
  `availablePageCount`, `LaunchpadPageIndicatorView`, "%d páginas".
- Grade centralizada.

## Implementação

- **`src/config.rs` + `config/default.toml`** — novas chaves em `[ui.icons]`:
  `rows` (linhas por página), `grid_mode` (`scroll`/`pages`) e `max_grid_width`
  (largura máxima da grade), com validação (`grid_mode` deve ser `scroll` ou
  `pages`, `rows ≥ 1`, `max_grid_width > 0`). Configurações parciais herdam os
  defaults pela mesclagem em memória (SPEC 11.6).
- **`src/ui.rs`** — `icons_view` reescrita para a distribuição LaunchOS:
  - grade fixa de `columns × rows`; a largura da célula deriva da largura da
    grade, dos espaçamentos e do número de colunas, e o **tamanho do ícone é
    limitado por essa largura** (auto-derivação, com `icon_size` como teto);
  - a grade é **centralizada** e limitada por `max_grid_width`;
  - `grid_mode = "scroll"` → uma única grade verticalmente rolável;
    `grid_mode = "pages"` → páginas fixas de `columns × rows` itens com
    **indicador de páginas** e navegação;
  - cartão no modo Configurações alterna o estilo (`toggle_grid_mode`).
- **`src/main.rs`** — `State.icons_page` (página atual) e `toggle_grid_mode`
  (alterna `scroll`/`pages` e reseta a página); a escolha é persistida no estado
  da sessão (`state.toml`).
- **Teste novo** `icon_grid_distribution_defaults_and_validation` (defaults
  válidos, `grid_mode` inválido rejeitado, herança de config parcial).

## Migração da configuração do usuário

O `config.toml` em `~/.config/ali-glass/` foi migrado para valores ao estilo
LaunchOS, **com backup prévio** (`config.toml.bak.20261231-232159`):

- `[ui.icons]`: `columns = 8`, `rows = 5`, `grid_mode = "scroll"`,
  `max_grid_width = 1600.0`, `column_spacing = 32.0`, `row_spacing = 32.0`
  (preservando `tile_width`/`icon_size = 128` e o acabamento de ícone).
- Tema, restante do `config.toml` e temas (`theme_day.toml`/`theme_night.toml`)
  inalterados.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **56 passed, 0 failed** (55 anteriores + 1 novo).
- `cargo build --release`: OK.
- O binário release carregou o `config.toml` migrado do usuário **sem** cair em
  defaults embutidos (único erro esperado: sem compositor Wayland no sandbox).
- `python3 -c "import tomllib"` validou o TOML migrado (`columns=8, rows=5,
  grid_mode=scroll, max_grid_width=1600`).

## Pendente

- Confirmação **visual** no Hyprland do usuário (não usei `ydotool`, conforme
  orientação): a grade LaunchOS centralizada e os dois estilos de transbordo
  (rolagem/páginas) via cartão do modo Configurações.