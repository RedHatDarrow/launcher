# Status 31 — Glifo de engrenagem ampliado em ~30% dentro do cartão

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).  
> **Data:** 31/12/2026  
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.14.

## O que mudou

O ícone de Configurações (glifo ⚙ `U+2699`) do `ViewModeSwitch` estava pequeno
em relação aos três ícones por primitivas. A pedido do usuário, o glifo foi
ampliado em **1,3× (≈30%)** dentro da caixa do botão:

- `src/ui.rs` (`mode_icon`): o ramo `ViewMode::Settings` agora calcula
  `gear = icon_size * 1.3` e renderiza `col().size(gear, gear).center()` com
  `txt("\u{2699}", gear, …)`. O contêiner quadrado cresce junto com o glifo,
  mantendo a centralização perfeita nos dois eixos dentro do cartão fixo
  (`button_side = icon_box + 2 × padding_vertical`); o glifo de ~46,8 px
  continua dentro do cartão de 54 px.
- Comentários de `src/ui.rs` e a seção 7.2 da SPEC (3.13 → 3.14) atualizados.

Inalterados: os três ícones por primitivas, a pílula azul de seleção com
inversão do ícone, os tooltips por hover e o clique de troca de layout.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 40/40 passando.
- `cargo build --release`: OK — binário `target/release/ali-glass`
  recompilado.
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).