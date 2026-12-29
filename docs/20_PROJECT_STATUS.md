# Ali Glass — Project Status 20

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.4
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Correção do `ViewModeSwitch`: a seleção volta a usar o azul; o que se inverte é a cor do ícone.

---

## 1. Solicitação do usuário

"por que vc mudou a cor de seleção do ícone de layout? eu disse para manter o
azul que tinha antes. vc mudou para um cinza. volte para o azul. a cor que
devia mudar era a do ícone não a do fundo/seleção."

## 2. Situação anterior (SPEC 3.3 — interpretação equivocada)

A versão 3.3 interpretou "inverter a cor do ícone" como inversão das cores de
fundo e glifo: o botão ativo era preenchido com a cor primária do texto
(`text_primary = "#25292F"`, que aparece como cinza) e o glifo na cor da
folha, sem azul de seleção. O usuário pediu o comportamento oposto: manter o
azul de seleção e inverter somente a cor do ícone.

## 3. O que foi feito

### `src/ui.rs` (`mode_switch`)

- Botão ativo: pílula preenchida novamente com `active_background_color`
  (`#0A84FF`, opacidade `active_background_opacity = 0.84`) — o azul de
  seleção anterior.
- A cor que muda na seleção é a do **ícone**: o glifo é pintado na cor da
  folha (`sheet.color = "#e4e7eC"`) em vez da cor primária do texto
  (`text_primary`) — inversão da cor do ícone.
- Botões inativos inalterados: `inactive_background_color`/opacity, borda e
  glifo na cor primária.

### `config/default.toml`

- Comentário de `active_background_color` atualizado: a chave volta a ser
  usada (pílula azul de seleção); removida a marcação DEPRECATED.

### `src/config.rs`

- Comentário de documentação de `active_background_color` atualizado. Nenhuma
  mudança de schema/validação.

### `docs/ALI_GLASS_SPEC.md` — 3.3 → 3.4

- Cabeçalho (versão 3.4) e histórico de versões.
- Seção 7.2: modo ativo destacado pela pílula azul de seleção combinada com a
  inversão da cor do ícone.
- Seção 7.8 (paleta): linha "Modo ativo (pílula invertida)" `#25292F`
  substituída por "Modo ativo (pílula azul)" `#0A84FF`/0.84; parágrafo do azul
  atualizado (azul sinaliza seleção da pesquisa e do modo ativo).
- Seção 11.5 `[ui.mode_switch]`: `active_background_color` volta a ser usada.

## 4. Evidência de verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 34 passed, 0 failed.
- `cargo build --release`: OK — `target/release/ali-glass` recompilado.

## 5. Pendências conhecidas

- Validação visual final cabe ao usuário no Hyprland (sandbox sem display).