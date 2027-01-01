# Status 34 — Layout Settings como grade de cartões de duas colunas

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 31/12/2026
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.17.

## O que mudou

O usuário apontou que o layout **Settings** estava formatado como o layout
**List** (linhas de largura total empilhadas) e pediu a formatação como o
layout **Cards**, porém com apenas **duas colunas**.

- `src/ui.rs`:
  - `settings_view` agora agrupa os cartões em linhas de `columns` cartões
    (máximo 1) usando `row().gap(column_spacing).items_center()`, exatamente
    a estrutura de `cards_view`; o bloco total continua centralizado na
    largura disponível da PresentationLayer.
  - `setting_row` → `setting_card` e `theme_toggle_row` → `theme_toggle_card`:
    o cartão externo passou de `.w_full()` para `.w(settings.card_width)`
    (largura fixa, como os cartões do layout Cards). A estrutura interna
    (ícone + coluna de texto + chip de valor) e o botão interativo day/night
    do cartão de tema foram preservados.
- `src/config.rs` + `config/default.toml`: novas chaves em `[ui.settings]` —
  `columns = 2`, `column_spacing = 16.0` e `card_width = 320.0`; validação de
  `card_width` (positiva) e `column_spacing` (não negativa). Configs antigas
  com `[ui.settings]` herdam as novas chaves dos defaults embutidos
  (ordem de merge da spec 11.6).
- Teste novo: `settings_layout_defaults_to_a_two_column_card_grid` (defaults
  e herança em config parcial).
- SPEC 3.16 → 3.17: seção 7.2 (apresentação do layout Configurações), seção
  11.6 (`[ui.settings]`), cabeçalho e histórico.

Inalterados: os demais layouts, o cartão de tema interativo, os ícones do
`ViewModeSwitch`, os atalhos Alt+1..4 / Ctrl+, e o mecanismo de temas.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 41/41 passando (40 anteriores + 1 novo).
- `cargo build --release`: OK — binário `target/release/ali-glass`
  recompilado.
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).