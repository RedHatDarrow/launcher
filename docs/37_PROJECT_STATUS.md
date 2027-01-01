# Status 37 — Rótulo de valor ancorado à direita dos cartões de Configurações

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.20.

## O que mudou

A pedido do usuário: em cada cartão do layout **Settings**, o rótulo que contém o
valor do parâmetro ao vivo — fundo azul (`value_chip_color`, texto branco),
incluindo o botão dia/noite no cartão do tema — passa a ser **ancorado à direita
do cartão**, respeitando todos os valores de padding/borda do cartão (antes o
rótulo aparecia colado ao texto, à esquerda do cartão).

- **Causa:** o cartão (`el()` = flex row)media o filho pela largura do conteúdo;
  a linha interna de `setting_card`/`theme_toggle_card` tinha largura automática,
  então o espaçador `el().grow(1.0)` não tinha espaço livre para absorver e o
  chip ficava ao lado do texto.
- **Correção (`src/ui.rs`):** a linha interna de ambos os cartões passa a
  ocupar a caixa de conteúdo do cartão com `.w_full()` (100% da largura após o
  padding e a borda do cartão). O espaçador `grow(1.0)` absorve agora o espaço
  livre e empurra o rótulo para a borda direita da caixa de conteúdo — o rótulo
  fica sempre dentro do cartão, nunca sobre a borda nem fora dele.
- Comentários das duas funções documentam a regra (SPEC 7.2).
- SPEC 3.19 → 3.20: seção 7.2 (ancoragem do rótulo de valor), resumo normativo,
  cabeçalho (a linha de versão, antes desatualizada em 3.18, foi realinhada à
  baseline) e histórico.

Inalterados: o desenho dos cartões (superfície, borda, raio), as cores do chip,
o cartão de tema interativo (dia/noite), a largura/colapso da grade e os demais
layouts.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 49/49 passando.
- `cargo build --release`: OK — binário `target/release/ali-glass` recompilado.
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).