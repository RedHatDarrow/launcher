# Status 76 — Tipografia UNA ancorada na grade de Ícones (SPEC 3.50)

**Data:** 02/01/2027 · **Branch:** `rune-migration` · **SPEC:** 3.49 → **3.50**

## Pedido do usuário

> «Faça com que o tamanho de fonte que o layout tem para um ícone de 128, esse mesmo tamanho de
> fonte atribua no layout 'Cards', no 'List' e no 'Settings', em seus tamanhos de ícones padrão, a
> saber, 96, 80, 80. Então 96 de Cards ganha o mesmo tamanho de fonte que 128 de Icons, 80 de List
> ganha o mesmo tamanho de fonte que 128 de Icons, e Settings a mesma coisa. Cuide para que, em
> cada layout, quando o ícone aumentar/diminuir de tamanho, a fonte mude da mesma forma que no
> layout 'Ícones'.»

## Implementação

- **`src/ui.rs`** — `proportional_font_sizes(icon_size, âncora)` passa a receber a âncora do layout e
  devolve `(principal, secundário) = (24 × ícone / âncora, piso 10 px; 2/3 do principal)`, com
  `REFERENCE_LABEL_FONT = ícone de referência 128 × 3/16 = 24 px`. Todos os quatro layouts (grade de
  Ícones, `app_card` de Cartões/Lista e cartões de Configurações, chip de valor e lápis) pedem a
  mesma função.
- **`src/config.rs`** — âncoras explícitas espelhando `config/default.toml`:
  `REFERENCE_ICON_SIZE = 128.0` (Ícones), `CARDS_DEFAULT_ICON_SIZE = 96.0`,
  `LIST_DEFAULT_ICON_SIZE = 80.0`, `SETTINGS_DEFAULT_ICON_SIZE = 80.0`, mais o helper
  `typography_anchor_for`.
- **Efeito prático:** Cartões (96), Lista (80) e Configurações (80) passam a exibir **24 px** de
  rótulo principal no estado padrão — o mesmo tamanho que a grade de Ícones tem no ícone 128 — em
  vez de 18/15/15 px. O texto secundário (descrição/categoria) fica em **16 px** (2/3).
- **Escalonamento:** linear com o ícone, igual à grade — ícone 192 em Cartões → 48 px; 160 em Lista →
  48 px; piso de legibilidade 10 px mantido.
- Nenhuma chave de configuração foi criada, aposentada ou alterada nesta rodada.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **87 passed, 0 failed** (85 anteriores + 2 novos).
  - `every_layout_shares_one_reference_typography` — 128/96/80 nas âncoras próprias → 24 px (2/3 = 16);
    um layout com tamanho fora da escala mantém a escala 3/16.
  - `typography_anchors_match_the_embedded_defaults` — as âncoras não podem divergir dos defaults embutidos.
  - `fonts_scale_with_the_icon_size_like_the_icons_grid` — 192→48, 160→48, piso 10, âncora degenerada.
- `cargo build --offline --release`: binário `target/release/ali-glass` recompilado.
- **SPEC 16.5 (validação por screenshot):** não executada — ydotool proibido por padrão desde
  2027-01-01 e nenhuma captura foi solicitada nesta rodada. Para conferir:
  `python3 scripts/capture_states.py --only 01_icons_day,04_cards_day,05_list_day,08_settings_day`.
