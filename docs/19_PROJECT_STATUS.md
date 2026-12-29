# Ali Glass — Project Status 19

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.3
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Seletor de modo: ícone invertido quando selecionado (sem azul de seleção) e glifos com o dobro do tamanho.

---

## 1. Solicitação do usuário

"o ícone de layout, quando selecionado, deve inverter a cor do ícone, não o
azul da seleção. os ícones de layout devem ser o dobro do tamanho que são
agora."

## 2. Situação anterior

- O botão do `ViewModeSwitch` correspondente ao layout ativo era pintado com a
  cor de destaque azul (`active_background_color = "#0A84FF"`, opacidade
  `0.84`); o glifo mantinha a cor primária do texto em todos os estados.
- `icon_font_size` padrão era `18.0`.

## 3. O que foi feito

### `src/ui.rs` (`mode_switch`)

- **Seleção por inversão do ícone:** o botão ativo agora é preenchido com a cor
  primária do texto (`text_primary`, opacidade `active_background_opacity`) e o
  glifo é pintado na cor da folha (`sheet.color`) — o ícone inverte as cores de
  primeiro plano e fundo. Nenhuma cor de destaque azul é usada.
- Botões inalterados: mantêm a superfície inativa
  (`inactive_background_color`/`inactive_background_opacity`), borda e glifo na
  cor primária.
- `active_background_color` deixa de ser consultado na renderização (a chave
  permanece no schema para desserialização de configs existentes — mesmo
  padrão da chave `[ui].subtitle` obsoleta).

### `config/default.toml`

- `icon_font_size`: `18.0` → `36.0` (dobro, a pedido do usuário).
- `active_background_color` marcada como DEPRECATED/ignorada no comentário.

### `src/config.rs`

- Comentários de documentação atualizados (`icon_font_size`,
  `active_background_color`). Nenhuma mudança de schema/validação:
  `icon_font_size` continua validado por `finite_positive` (36.0 é válido) e a
  chave legada continua aceita.

### `docs/ALI_GLASS_SPEC.md` — 3.2 → 3.3

- Seção 7.2: modo ativo destacado pela inversão do ícone; sem cor de destaque.
- Seção 7.8 (paleta): linha "Modo ativo" substituída por "Modo ativo (pílula
  invertida)" `#25292F`/0.84 + "Glifo do modo ativo" `#e4e7eC`/1.0; parágrafo
  do azul restrito à seleção da pesquisa.
- Seção 11.5 `[ui.mode_switch]`: `active_background_color` obsoleta/ignorada;
  `icon_font_size` default `36.0`.
- Cabeçalho (versão 3.3) e histórico de versões.

## 4. Evidência de verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 34 passed, 0 failed.
- `cargo build --release`: OK — `target/release/ali-glass` (~44 MB, 14:38).

## 5. Pendências conhecidas

- Nenhuma específica deste milestone. Validação visual final cabe ao usuário no
  Hyprland (sandbox sem display).