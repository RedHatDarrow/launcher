# Status 74 — proporção 3/16 generalizada para todos os layouts (SPEC 3.48)

**Branch:** `launchos` · **Data:** 02/01/2027 · **Spec:** 3.47 → **3.48** (docsOnly do schema: chaves aposentadas)

## Pedido

«agora aplique o mesmo padrão, a mesma proporção, aos outros layouts, de modo que quando mudarem o tamanho do ícone, o tamanho da fonte mude proporcionalmente.»

## Implementação

- `src/ui.rs`: novo helper puro `proportional_font_sizes(icon_size)` → `(principal, secundário)` = `(ícone × 0,1875 com piso 10, 2/3 do principal)`.
  - **Ícones:** rótulo da grade = principal (comportamento do 3.47, agora via helper).
  - **Cartões:** título = principal; descrição/categoria = secundário (antes 16/12/11 px fixos com ícone 96 → agora 18/12/12, todos escalando).
  - **Lista:** título = principal; categoria = secundário (antes 15/12 com ícone 80 → agora 15/10).
  - **Configurações:** título = principal; descrição = secundário; **chip de valor e lápis usam o principal** (antes 13 px fixos com ícone 80 → agora 15).
- `src/config.rs` + `config/default.toml`: **8 chaves aposentadas** — `title_font_size`/`description_font_size`/`category_font_size` de `[ui.cards]`, `title_font_size`/`category_font_size` de `[ui.list]`, `title_font_size`/`description_font_size`/`value_font_size` de `[ui.settings]` — removidas do schema e listadas em `RETIRED_KEYS` (configs existentes, inclusive a do usuário, continuam a carregar; chaves descartadas na carga).
- Testes: novo `every_layout_scales_its_fonts_with_the_icon_size` (128→24/16, 96→18/12, 80→15/10, piso 10); `retired_keys_are_stripped_before_deserialization` cobre as 8 novas chaves.

## Verificação (SPEC 16.5)

- `cargo check`: 0 erros, 0 avisos. `cargo test --release`: 83/83. `cargo build --release`: OK.
- **Validação visual por screenshot: NÃO executada** — ydotool proibido por padrão (memória do projeto, 2027-01-01) e nenhuma captura pedida nesta rodada; mudança puramente de código (tipografia derivada), sem alteração de temas/geometria. Para conferir: `scripts/capture_states.py --only 01_icons_day,04_cards_day,05_list_day,08_settings_day`.
- Config do usuário intocada (as chaves removidas nela são aposentadas na carga).

## Pendente

- Captura de verificação visual quando o usuário autorizar (SPEC 16.5).