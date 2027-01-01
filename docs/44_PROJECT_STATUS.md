# Status 44 — estilo visual LaunchOS no layout Ícones (e inspiração nos demais)

> Snapshot de progresso (metodologia `docs/WHAT.md`): a especificação normativa
> permanece em `docs/ALI_GLASS_SPEC.md` (agora **3.27**); este arquivo registra
> apenas o estado verificado nesta sessão.

## Pedido do usuário

> "LEIA OS DOIS ARQUIVOS EM ORDEM e implemente essas características
> perfeitamente. Se algo entrar em conflito com nossas especificações
> anteriores, pergunte ao usuário." (referências
> `docs/LAUNCHOS_UI_REFERENCE.md` e `docs/LAUNCHOS_UI_REFERENCE_4K.md`)

Escopo confirmado com o usuário antes de implementar:

> "adicione todo o estilo visual de 'LaunchOS' para o layout 'Icones', no
> entanto, dentro da folha. Se inspire no estilo do 'LaunchOS' para ajustar os
> outros layouts, inclusive 'Settings'. não use uma janela separada para as
> configs do app (...) use nosso layout 'Settings' aprimorado e inspirado. não
> copie a dock, obviamente, e mais nada que não faça parte da interface do
> próprio 'LaunchOS', ou seja, nada que aparece por causa do 'macos'."

## Conflitos com a SPEC anterior (resolvidos com o usuário)

- A referência descreve um modo fullscreen **sem folha** (grid flutuando no
  scrim) e uma **dock** separada na base. O usuário decidiu **manter fundo +
  folha** e placing todo o LaunchOS **dentro da folha**, **sem dock**.
- A janela de **Settings** de 5 abas do LaunchOS **não** foi replicada: o
  projeto mantém o layout **Settings** próprio (grade de cartões de duas
  colunas), agora com a barra de pesquisa LaunchOS compartilhada.
- Elementos exclusivos do macOS (Finder/Lixeira, indicadores de app em execução,
  menu bar, traffic lights, "Show in Finder", "Move to Trash") **não** foram
  copiados.

## Implementado (SPEC 3.27) — tudo em `src/ui.rs`

### 1. Barra de pesquisa LaunchOS (`search_field`)

- Pílula de vidro totalmente arredondada (raio = metade da altura), fill/borda do
  tema (`[ui.search].background_color` / `border_color`).
- Da esquerda para a direita: **lupa** (`loupe`, anel desenhado com primitivas —
  não há glifo monocromático de lupa confiável na fonte padrão), **campo de uma
  linha** (`single_line`, caret rola dentro do campo) e **botão circular «…»**
  (`search_more_button`) à direita, que abre o layout Configurações. O menu
  global completo do LaunchOS (Sort By / Display Mode / …) fica para uma fase
  futura.

### 2. Rótulos da grade semibold + uma linha com reticências

- `label_font` (peso 600) para os rótulos dos tiles; corpo de texto segue regular.
- `ellipsize` + `label_char_budget` (puros, testados) cortam o nome em uma linha
  com "…" quando excede a largura do tile (orçamento conservador ~0.58em/char).

### 3. Pontos de paginação LaunchOS (`page_indicator`)

- Página ativa em cor **sólida**, demais **esvaecidas** (40%); agora na **cor de
  texto do tema** (visível em day/night) em vez do accent fixo. O parâmetro
  `switch_settings` foi removido de `page_indicator`/`icons_view`.

### 4. Demais layouts (inspiração)

- **Cartões / Lista / Configurações** já traziam o acabamento LaunchOS
  (gradiente vertical, sombra, hover — Status 40/41) e **herdam** a nova barra de
  pesquisa (cabeçalho compartilhado). O layout **Settings** permanece a grade de
  cartões de duas colunas (sem janela separada), conforme o usuário.
- O fundo/backdrop e a folha/foreground permanecem inalterados.

## Verificação nesta sessão

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **70/70** passaram, incluindo os 2 novos:
  - `ui::tests::ellipsize_keeps_short_names_and_truncates_long_ones`
  - `ui::tests::label_char_budget_shrinks_with_narrower_tiles`
- `cargo build --release`: binário `target/release/ali-glass` recompilado (mais
  novo que `src/ui.rs`).

## Pendente

- Confirmação visual no Hyprland do usuário (ydotool não usado, por orientação):
  barra de pesquisa em pílula com lupa + «…», rótulos semibold com reticências e
  pontos de paginação sólido/esvaecido em todos os layouts.
- Fase futura (não pedida nesta): menu global do «…», pastas/drag-and-drop e
  hover-scale dos tiles.