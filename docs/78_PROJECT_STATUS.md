# STATUS 78 — Subtítulo a ~2/3 do título, sempre inteiro na escala recomendada

**Data:** 02/01/2027 · **Baseline normativa:** SPEC 3.52 (antes 3.51) · **Branch:** `launchos`

## Pedido

«faça com que os subtítulos dos apps em todos layouts tenham cerca de 2/3 do próprio título do aplicativo. faça com que o valor do subtítulo não seja um número fracionário e sim um inteiro e tente alinhá-lo com um dos valores que são indicados.»

## Contexto

Desde a SPEC 3.48/3.50 a tipografia é UNA e ancorada na grade de ícones: o rótulo principal vale
`24 × ícone / âncora do layout` e o secundário era `2/3` exato do principal. Como as âncoras dos
layouts Cartões (96) e Lista/Configurações (80) não são múltiplos que garantam 2/3 inteiro para
todos os presets, vários tamanhos secundários eram fracionários (10.67, 13.33, 18.67, 19.2…).

## Valores recomendados (pesquisa da SPEC 3.47, reaproveitada)

A escala recomendada de tamanhos de fonte (MDN; Material 3 acrescenta 22) é de **inteiros**:
12/14/16/18/20/24 (Material: 12/14/16/22/24). A escada adotada é a **escada par** que contém
todos esses valores e se estende proporcionalmente: **8/10/12/14/16/18/20/22/24/26…** — como o
rótulo principal é sempre múltiplo de 3 (grade) ou derivado de presets múltiplos de 16, o encaixe
à escada par mantém o subtítulo «cerca de 2/3» sem nunca ser fracionário.

## Mudanças

### `src/ui.rs`

- `subtitle_font_size(main)` — helper puro: `main × 2/3`, arredondado ao **inteiro par mais
  próximo**, piso `MIN_SUBTITLE_FONT = 8`. O desvio do encaixe nunca excede 2 px do 2/3 exato.
- `proportional_font_sizes(icon_size, âncora)` passa a devolver
  `(principal, subtitle_font_size(principal))` — a regra única vale para os quatro layouts
  (rótulo da grade, título+descrição/categoria dos cartões, título+categoria das linhas e
  título+descrição dos cartões de Configurações).
- Testes:
  - `subtitle_is_always_an_integer_on_the_recommended_ladder` (novo): para **todos os presets
    32–256 dos quatro anchors**, o secundário é inteiro da escada par (≥ 8) e desvia ≤ 2 px do
    2/3 exato; nos quatro âncoras-padrão o par permanece 24 → 16.
  - Teste de pisos atualizado: caso degenerado (ícone mínimo) agora exige secundário **8**.

## Docs

- `docs/ALI_GLASS_SPEC.md` 3.51 → **3.52**: cabeçalho/Estado, seção 7.2, tabelas dos layouts
  (`[ui.cards]` descrição/categoria), listas de fontes derivadas dos três layouts, resumo
  normativo e histórico.
- Este snapshot.

## Verificação

| Verificação | Resultado |
|---|---|
| `cargo test --offline --release` | **89 passed, 0 failed** |
| `cargo build --offline --release` | OK |
| `cargo check --offline` | 0 erros, 0 avisos |
| Screenshot (SPEC 16.5) | **não executado** — ydotool proibido por padrão; capturar com `scripts/capture_states.py --only 02_cards_day,03_list_day,08_settings_day` |

## Pendente

- Validação visual por screenshot dos layouts com subtítulo (Cartões, Lista, Configurações).
- Backlog de produto em `docs/RELATORIO_DE_ERROS.md` (biblioteca real, pastas, etc.) — inalterado.