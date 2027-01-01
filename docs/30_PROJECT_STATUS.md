# Status 30 — Ícone de Configurações volta ao glifo de engrenagem ⚙, perfeitamente centralizado

**Data:** 2026-12-31
**Escopo:** código (`src/ui.rs`), SPEC 3.12 → 3.13, documentação.

## Implementação

A pedido do usuário: dos quatro ícones do `ViewModeSwitch`, **todos ficaram bons
exceto o de Configurações** — o desenho por primitivas (círculo com quatro
dentes, `settings_gear`) foi rejeitado. O ícone volta ao **glifo de engrenagem**
⚙ (`U+2699`) que era o anterior aprovado.

### `src/ui.rs`

- `mode_icon(...)`: o ramo `ViewMode::Settings` passa de
  `settings_gear(c, icon_size)` para um contêiner `icon_box × icon_box` com
  `.center()` envolvendo o glifo `txt("\u{2699}", icon_size, c)`. O contêiner
  centralizado remove a folga de métricas de fonte: a caixa do texto é
  centralizada nos dois eixos dentro da mesma caixa de conteúdo dos outros
  ícones, deixando o glifo perfeitamente centralizado no botão.
- A função `settings_gear` foi **removida** (código morto — padrão do projeto:
  `cargo check` com 0 avisos).
- **Inalterado:** os ícones de Ícones (`icons_grid`), Cartões (`cards_stack`) e
  Lista (`list_bars`) seguem desenhados por primitivas, preenchendo exatamente
  a caixa `icon_box × icon_box`; a caixa fixa do botão
  (`button_side = icon_box + 2 × padding_vertical`), a centralização perfeita,
  a pílula azul de seleção com inversão da cor do ícone, os tooltips e o
  `on_press` não mudam. Nenhum arquivo de configuração foi alterado.

## Verificação

Executado no checkout com a dependência `rune` fixada por `rev` já baixada:

- `cargo check`: 0 erros, **0 avisos**.
- `cargo test --release`: 40 passed, 0 failed.
- `cargo build --release`: binário `target/release/ali-glass` recompilado.

## Pendências

- Confirmação visual no Hyprland do usuário (glifo ⚙ perfeitamente centralizado
  na caixa fixa, junto dos três ícones por primitivas).