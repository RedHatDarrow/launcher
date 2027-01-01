# Status 42 — Correção do modo `pages`: página recortada e ajustada à altura

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.25.

## O que estava quebrado

No modo `pages` da grade de Ícones (introduzido no Status 41), a view emitia
**todos** os aplicativos de uma vez — não havia recorte por página. Resultado
observado pelo usuário: nenhum indicador de páginas visível e todos os itens
empilhados em linhas até extrapolar os limites da folha e do monitor.

## Causa raiz

`icons_view` ignorava `grid_mode` na hora de fatiar a lista: renderizava a
lista inteira (`apps`) em vez da fatia `columns × rows` da página atual, e não
havia nenhum ajuste vertical para caber na área de apresentação — o conteúdo
crescia sem limite e empurrava o indicador para fora da tela.

## Correção

- **`src/ui.rs`** — novos helpers puros (testáveis sem UI):
  - `paginate(apps, columns, rows, page)`: recorta a lista filtrada na página
    atual (`columns × rows` itens), conta as páginas e limita o índice atual
    (página fora de faixa é truncada à última);
  - `fit_paged_icon_size(...)`: maior tamanho de ícone que faz as `rows` linhas
    (ícone + rótulo) **mais o indicador de páginas** caberem na altura de
    apresentação disponível, limitado pelo tamanho configurado, pelo teto de
    largura da célula e por um piso mínimo; altura desconhecida (≤ 0) devolve o
    teto de largura.
  - `icons_view` agora: em modo `pages` renderiza **apenas a página atual** e
    ajusta o ícone verticalmente; em modo `scroll` mantém o comportamento
    anterior (grade única rolável). O indicador (`page_indicator`) só é emitido
    em modo `pages`.
- **`src/main.rs`** — `State.header_height` é medido em runtime via
  `on_layout_tx` no cabeçalho (altura independente do conteúdo; uma estimativa
  por fontes semeia o primeiro frame). `sheet()` calcula a altura de
  apresentação disponível (altura da folha assentada − padding − altura do
  cabeçalho − espaçamento de seção) e a repassa a `app_presentation` →
  `icons_view`. Em modo `pages` a grade não é embrulhada em `scroll` (navega-se
  pelos pontos do indicador); os demais modos rolam normalmente.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **63 passed, 0 failed** (56 anteriores + 7 novos:
  `paginate_splits_the_list_into_fixed_pages`,
  `paginate_clamps_an_out_of_range_page_to_the_last_one`,
  `paginate_handles_empty_and_degenerate_inputs`,
  `paginate_single_page_when_everything_fits`,
  `fit_paged_icon_size_shrinks_to_fit_the_available_height`,
  `fit_paged_icon_size_returns_width_cap_when_height_is_unknown`,
  `fit_paged_icon_size_never_exceeds_the_width_cap_or_the_floor`).
- `cargo build --release`: OK — binário `target/release/ali-glass`
  recompilado e mais novo que as fontes.
- SPEC atualizada 3.24 → **3.25** (seção 7.2: contrato de página recortada +
  ajuste de altura; resumo normativo; histórico; linha de Estado).

## Pendente

- Confirmação **visual** no Hyprland do usuário (não usei `ydotool`, conforme
  orientação): no modo `pages`, uma página por vez com o indicador de páginas
  visível na base da grade, sem extrapolar a folha nem o monitor; o modo
  `scroll` continua rolável.