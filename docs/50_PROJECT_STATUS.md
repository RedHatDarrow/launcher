# Status 50 — alinhamento da última linha das grades (SPEC 3.32)

**Data:** 02/01/2027
**Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.32
**Branch:** `launchos`

## Pedido do usuário

> "a última linha de todos layouts não deve centralizar. deve ter seu primeiro
> elemento alinhado verticalmente ao primeiro elemento das outras linhas"

## Causa

Em `src/ui.rs`, cada linha das grades (Ícones, Cartões, Configurações) era uma
`row()` de largura variável (conteúdo) dentro de uma coluna
`col().items_center().w_full()`. Linhas completas mediam a largura total da
grade, mas a **linha final incompleta media menos** — e, sendo centralizada
pela coluna, seu primeiro elemento saía da coluna das demais linhas.

## Correção

- `src/ui.rs`: nova função pura `grid_row_width(count, item_width, gap)` =
  `count × item_width + gap × (count − 1)`. Cada linha — inclusive a última —
  agora recebe `.w(grid_row_width(...))`:
  - **Ícones:** `grid_row_width(columns, pitch_h, 0.0)` (células sem gap);
  - **Cartões:** `grid_row_width(columns, settings.width, settings.column_spacing)`;
  - **Configurações:** `grid_row_width(column_count, card_width, gap)`.
  Com a largura total da grade, os itens se alinham a partir do início da
  linha (alinhamento principal padrão do flexbox no Rune: `justify-content:
  normal` = start) e o primeiro elemento de cada linha permanece na mesma
  coluna. O bloco da grade continua centralizado na folha (a coluna mantém
  `items_center().w_full()`).
- **Lista:** inalterada — linhas de largura total em coluna única; o primeiro
  elemento já alinhava por construção.

## Teste novo

- `ui::tests::grid_row_width_is_the_full_row_extent` — largura de linha com 0,
  1, 6 e 8 itens, com e sem gap.

## Verificação (executada nesta sessão)

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **72/72** passaram (71 anteriores + 1 novo).
- `cargo build --offline --release`: OK — binário
  `target/release/ali-glass` recompilado.
- Confirmação visual no Hyprland do usuário pendente (ydotool não usado, por
  orientação).

## Pendências

- Nenhuma nova. Confirmação visual do alinhamento da última linha nos layouts
  Ícones, Cartões e Configurações cabe ao usuário ao reexecutar o app.
