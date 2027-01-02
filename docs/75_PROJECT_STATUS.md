# Status 75 — Largura do cartão do layout Cartões derivada do ícone (SPEC 3.49)

**Data:** 02/01/2027 · **Branch:** `rune-migration` · **SPEC:** 3.48 → **3.49**

## Pedido do usuário

> «vamos mudar o cartão no layout cards. a largura do cartão vai ser atrelada a largura
> do ícone. a partir de agora o cartão terá a largura igual a 3 vezes o ícone atual
> mais a largura do padding dos dois lados, ou seja padding × 2.»

## Implementação

- **`src/ui.rs`** — novo helper puro `cards_card_width(icon_size, padding) = 3 × ícone + 2 × padding`, com teste `cards_card_width_is_three_icons_plus_both_paddings` (318 px no default 96+15; escala linear; padding zero → 3×ícone). `cards_view` deriva a largura do cartão do `icon_size` vigente (`settings.icon_size`) em vez de usar uma chave fixa; `app_card` recebe a largura derivada. Grades: cada linha continua na largura total da grade (`grid_row_width`) e o bloco permanece centralizado na folha — o primeiro cartão de cada linha (inclusive a última) permanece alinhado (SPEC 3.32).
- **`src/config.rs`** — campo `width` removido de `CardsUiConfig`; validação de `ui.cards.width` removida; chave **aposentada** em `RETIRED_KEYS` (configs existentes continuam a carregar — a chave é descartada na carga). O teste `retired_keys_are_stripped_before_deserialization` passa a cobrir `ui.cards.width`.
- **`config/default.toml`** — chave `width = 255.0` removida de `[ui.cards]`, com comentário indicando a derivação.
- **Efeito prático:** o cartão acompanha o ciclo de tamanho de ícone do layout Configurações (Auto→32→…→256): ícone 96 + padding 15 → cartão **318** logical px; ícone 128 → **414**; ícone 64 → **222**.

## Não mudou

Padding (`15`), colunas (`3`), espaçamentos (`16`/`16`), fontes proporcionais 3/16 × ícone (SPEC 3.48), superfícies/bordas (`0.5`, SPEC 3.45), layout Configurações (largura própria derivada de runtime, SPEC 3.17/3.18) e layout Lista.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: 85 passed, 0 failed (84 anteriores + 1 novo).
- `cargo build --offline --release`: OK (binário mais novo que as fontes).
- **SPEC 16.5 (validação por screenshot):** não executada — ydotool proibido por padrão desde 2027-01-01 e nenhuma captura foi solicitada nesta rodada. Para conferir: `python3 scripts/capture_states.py --only 04_cards_day` (ou o usuário reiniciando o app). Mudança puramente de geometria de cartão; temas/cores intactos.