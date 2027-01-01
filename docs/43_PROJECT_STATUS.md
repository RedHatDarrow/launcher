# Status 43 — estilo de grade persistido + roda do mouse nas páginas

> Snapshot de progresso (metodologia `docs/WHAT.md`): a especificação normativa
> permanece em `docs/ALI_GLASS_SPEC.md` (agora **3.26**); este arquivo registra
> apenas o estado verificado nesta sessão.

## Pedido do usuário

> "adicione o modo scroll para os estados lembrados pós re execução. o modo
> página deve mudar de página com a roda do mouse."

## Implementado (SPEC 3.26)

### 1. Estilo de grade lembrado após reexecução

- `src/state.rs`: `InterfaceState` ganha `grid_mode: Option<String>`
  (`scroll`/`pages`); `UiState::new` passa a receber o estilo; `valid_grid_mode`
  rejeita valores inválidos; `apply_session` sobrescreve `ui.icons.grid_mode` do
  `config.toml` com o valor persistido. Cabeçalho do schema do `state.toml`
  atualizado.
- `src/main.rs`: `toggle_grid_mode` chama `persist_session()` (gravação atômica
  já existente — temp + rename, dir `0700`/arquivo `0600`, só em evento do
  usuário); `persist_session` inclui `config.ui.icons.grid_mode` no snapshot.
- Estados legados (gravados sem `grid_mode`) continuam válidos: a chave ausente
  não sobrescreve a configuração (`legacy_state_without_grid_mode_loads`).
- Sem migração no arquivo do usuário: `state.toml` existente continua válido e
  a chave entra no próximo save.

### 2. Roda do mouse muda de página (modo `pages`)

- `src/ui.rs`: a grade paginada ganha `on_wheel` — um entalhe para baixo avança
  uma página, para cima retorna, limitado na primeira/última página; zona morta
  (`WHEEL_PAGE_DEADZONE = 0.5` pt) contra jitter de trackpad.
- Helpers puros testáveis: `wheel_page` (navegação com clamp), `page_count`
  (mesma matemática de páginas de `paginate`) e `filtered_apps` (lista filtrada
  compartilhada pela apresentação e pela navegação — pesquisar estreita a
  navegação às páginas que os resultados ocupam).
- Modo `scroll` e os demais layouts continuam com rolagem contínua inalterada.

## Verificação nesta sessão

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **68/68** passaram, incluindo os 5 novos:
  - `state::tests::grid_mode_roundtrips_and_invalid_values_are_ignored`
  - `state::tests::legacy_state_without_grid_mode_loads`
  - `ui::tests::page_count_matches_the_paginate_page_math`
  - `ui::tests::wheel_page_advances_retreats_and_clamps`
  - `ui::tests::wheel_page_navigation_follows_the_filtered_list`
- `cargo build --release`: binário `target/release/ali-glass` recompilado.

## Pendente

- Confirmação visual no Hyprland do usuário (ydotool não usado, por orientação):
  alternar `scroll`/`pages` no cartão Configurações, reexecutar o app e conferir
  que o estilo persiste; em modo `pages`, girar a roda do mouse sobre a grade.