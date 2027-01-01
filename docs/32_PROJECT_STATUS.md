# Status 32 — Glifo de engrenagem ampliado em ~40% (relativo ao tamanho original)

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).  
> **Data:** 30/12/2026  
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.15.

## O que mudou

O usuário avaliou a ampliação de 1,3× (~30%) do glifo ⚙ como "quase" correta e
pediu um aumento de ~40% **em relação ao tamanho anterior à ampliação** (o
tamanho original do glifo, antes do fator 1,3×). O fator passou de 1,3× para
**1,4×**:

- `src/ui.rs` (`mode_icon`): o ramo `ViewMode::Settings` agora calcula
  `gear = icon_size * 1.4` (~50,4 px com `icon_font_size = 36`), ainda dentro
  do cartão fixo de 54 px (`button_side = icon_box + 2 × padding_vertical`).
  O contêiner quadrado cresce junto com o glifo, mantendo a centralização
  perfeita nos dois eixos.
- Comentários de `src/ui.rs`, a seção 7.2 e o cabeçalho da SPEC (3.14 → 3.15)
  atualizados.

Inalterados: os três ícones por primitivas, a pílula azul de seleção com
inversão do ícone, os tooltips por hover e o clique de troca de layout.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 40/40 passando.
- `cargo build --release`: OK — binário `target/release/ali-glass`
  recompilado.
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).