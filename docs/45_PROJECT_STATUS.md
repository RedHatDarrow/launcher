# 45 — Estado do projeto (SPEC 3.28)

**Data:** 01/01/2027 · **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.28

## Contexto

Avaliação visual do app por screenshots (grim + ydotool, com autorização e pausa
de 3 s por ação) contra `docs/LAUNCHOS_UI_REFERENCE.md` e
`docs/LAUNCHOS_UI_REFERENCE_4K.md`. Divergências encontradas e corrigidas nesta
rodada:

1. **Reflow no hover:** o tile sob o cursor crescía e empurrava os vizinhos
   (layout real). Corrigido com `El::hover_scale` (transformação apenas de
   pintura; layout/hit-testing mantêm o tamanho de repouso).
2. **Pontos de paginação sem feedback:** ao receberem o cursor revelam uma
   cápsula de vidro LaunchOS (UI-04), tintada dos materiais da barra de
   pesquisa; a cápsula é sempre layada (bounds estáveis) e pintada só no hover.
3. **Grade pequena demais em 4K:** o tamanho vinha de `icon_size` fixo
   (128) e `max_grid_width` (1600), bem abaixo das proporções da referência.
   A grade agora deriva o tamanho da área disponível (`fit_icon_size`, pura e
   testada): o bloco preenche a largura utilizável (`columns × PITCH_H_FACTOR`)
   e, em `pages`, ajusta à altura disponível. `icon_size` e `max_grid_width`
   viraram tetos opcionais: positivo = teto, `0` = automático (proporções da
   referência).
4. **Cartões de tamanho de ícone por layout** no modo Configurações (ciclo de
   presets com `Auto`), além do cartão de estilo de grade; o rótulo mostra
   `Auto` quando o tamanho é automático.

## Mudanças de código

- `src/ui.rs`: `fit_icon_size` (nova assinatura com `max_grid_width` e modo
  auto), `hover_scale` no tile, cápsula de vidro nos pontos de paginação,
  cartões de tamanho de ícone por layout em `settings_view`, rótulo `Auto`.
- `src/main.rs`: `cycle_icon_size` com ciclo Auto → 128 → … → 256 → Auto.
- `src/config.rs`: `ui.icons.icon_size` e `ui.icons.max_grid_width` aceitam
  `0` (automático); validação não-negativa no lugar de positiva.
- `config/default.toml`: `icon_size = 0.0`, `max_grid_width = 0.0` (automático)
  com comentário documentando a semântica.

## Migração de configuração do usuário

`~/.config/ali-glass/config.toml`: `[ui.icons] icon_size` 128 → 0 e
`max_grid_width` 1600 → 0 (automático). Backup:
`config.toml.bak.20270101-014709`. Demais layouts (cards/list/settings)
mantêm seus tamanhos fixos.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: todos os testes passam (inclui `fit_icon_size` com
  auto/teto/cap/altura/piso).
- `cargo build --release`: OK.
- Screenshots antes/depois no Hyprland do usuário (4K, tema night).

## Pendente

- Confirmação visual final do usuário no Hyprland.