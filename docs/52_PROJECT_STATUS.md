# Status 52 — rolagem invertida corrigida; captura da página 2 refeita

**Data:** 01/01/2027 · **Branch:** `launchos` · **SPEC:** 3.34

## O que foi pedido

1. "a rolagem do mouse no layout icones está invertida, tente para os dois
   lados para ver que há erro. depois concerte"
2. "refaça o procedimento de captura e refaça o screenshot" (página 2)

## Correção da rolagem (`src/ui.rs`)

- **Causa:** `wheel_page` tratava delta positivo como "para baixo". O Rune
  segue a convenção `wl_pointer` (ver `.rune-ref/rune-host-src/input/host_events/wheel.rs`,
  baseado em `MouseScrollDelta`): rolar a roda para baixo chega como delta
  **negativo**. O mapeamento estava invertido nos dois sentidos.
- **Fix:** delta negativo avança uma página, positivo retorna; zona morta e
  limites nas extremidades inalterados. Comentário do código normatiza a
  convenção; log `dbg-wheel` atrás de `ALI_DBG`.
- **Testes:** `wheel_page_advances_retreats_and_clamps` e
  `wheel_page_navigation_follows_the_filtered_list` reescritos para a
  convenção correta. `cargo test --release`: **72/72**.
- **Verificação ao vivo:** o usuário testou com mouse físico e confirmou
  ("a rolagem foi concertada"). ydotool **não** entrega eventos de roda ao
  overlay neste ambiente (0 eventos em ~10 entalhes em 4 execuções, log
  `ALI_DBG`), então a verificação automatizada dos dois sentidos é
  impossível por esse caminho.

## Captura refeita (`.screenshots/11_icons_pages_p2.png`)

- **Causa dos fracassos anteriores:** o `ydotool mousemove --absolute` opera
  numa escala de meia-resolução neste monitor: pedido (960,540) → cursor em
  (1920,1080) físico, medido com `hyprctl cursorpos` (escala 2.0 confirmada).
  Os cliques nos pontos do indicador caiavam fora e um clique vazar no
  backdrop fechava o app (`close_on_backdrop_click`).
- **Procedimento novo (`/tmp/cap_final.sh`):** escala medida com
  `hyprctl cursorpos` (signature lida de `/run/user/<uid>/hypr/`); posição
  do ponteiro corrigida em laço até bater com o ponto-alvo; clique no 2º
  ponto; página confirmada por pixel (indicador `[480, 125, 480]` → índice
  1 ativo); screenshot; app encerrado; state restaurado (`grid_mode =
  "scroll"`).
- **Resultado:** `11_icons_pages_p2.png` mostra a página 2 (tiles
  Sessions/Power/Display/Input Devices/Sounds/Notifications/Wallpapers/Icons)
  com o segundo ponto do indicador ativo. Verificado visualmente.

## Estado do ambiente

- `state.toml` do usuário e backup em `/tmp/ali_state_backup.toml`:
  `grid_mode = "scroll"`, `last_view_mode = "icons"`, `active_theme = "day"`.
- App fechado após cada execução; nenhum processo órfão.
- Binário release reconstruído com o fix (`target/release/ali-glass`).

## Pendências

- Nenhuma deste status. O relatório de erros
  (`docs/RELATORIO_DE_ERROS.md`) mantém os itens P0–P2 abertos
  (biblioteca real, pastas, persistência, pesquisa, Super+Q).