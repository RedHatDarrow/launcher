# Status 28 — Ícones do seletor de modo em quadrados fixos + tooltip por layout

**Data:** 2026-12-30
**Escopo:** código (`src/ui.rs`), SPEC 3.10 → 3.11, documentação.

## Implementação

Os quatro botões do `ViewModeSwitch` (seletor de layout no canto superior
direito do cabeçalho) passam a ter **tamanho fixo idêntico**, e cada um ganha um
**tooltip (balão) com o nome do layout** ao passar o cursor.

### `src/ui.rs` — `mode_switch`

- Novos parâmetros calculados uma vez, antes da closure `make_button`:
  - `icon_box = settings.icon_font_size` (caixa quadrada do ícone);
  - `button_side = icon_box + settings.padding_vertical * 2.0` (lado do botão).
- A closure `make_button` seleciona o rótulo do layout a partir de `mode`
  (`label_icons`, `label_cards`, `label_list`, `label_settings`), reaproveitando
  os mesmos rótulos configuráveis já usados no subtítulo do cabeçalho.
- O `el()` do botão troca `.padding(settings.padding_vertical)` por
  `.size(button_side, button_side).center()`: o botão é agora um quadrado de lado
  fixo, com o ícone centralizado, em vez de um retângulo cujo tamanho dependia da
  largura natural do glifo. Assim os quatro botões são **sempre do mesmo
  tamanho**, qualquer que seja o glifo.
- O mesmo `el()` recebe `.help(label)` + `.help_above()`: pairar sobre o ícone de
  um layout exibe um balão com o nome desse layout, desenhado acima do botão
  (invertendo para baixo quando não há espaço). Ambos são métodos nativos de
  `El` no Rune; nenhuma dependência nova foi adicionada.
- `mode_icon(...)` passa a receber `icon_box` (antes `settings.icon_font_size`,
  mesmo valor), mantendo o ícone na mesma caixa quadrada.
- O `row().gap(settings.gap).children([...])` que compõe os quatro botões não foi
  alterado.

### `src/ui.rs` — `cards_stack`

- A pilha de dois cartões do modo **Cartões** foi reescalada para **preencher a
  caixa do ícone**, de modo que o ícone tenha a mesma extensão visual dos glifos
  de texto dos outros layouts:
  - `gap = icon_size * 0.12` (antes `0.10`);
  - `card_h = (icon_size - gap) / 2.0` (antes `icon_size * 0.30`);
  - `card_w = icon_size * 0.84` (antes `icon_size * 0.72`);
  - raio dos cartões `card_h * 0.26` (antes `card_h * 0.30`).
- Permanecem dois cartões (não três), centralizados no eixo vertical por
  `.center()`, monocromáticos e independentes de fonte; a altura total da pilha
  (`2 * card_h + gap`) passa a ser exatamente `icon_size`.

### Comportamento

- Os quatro botões do seletor têm sempre o mesmo tamanho (quadrado de lado
  `icon_font_size + 2 × padding_vertical`); só a cor do ícone e a pílula de
  seleção mudam conforme o layout ativo.
- O ícone Cartões ocupa a mesma caixa do ícone dos demais layouts, alinhando a
  extensão visual das quatro alças do seletor.
- Passar o cursor sobre o ícone de um layout exibe o balão com o rótulo
  configurado desse layout; o clique continua alternando o modo como antes.

## Verificação

Executado no checkout com a dependência `rune` fixada por `rev` já baixada
(`--offline`, sem acesso à rede):

- `cargo check --offline`:
  - `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 1m 45s`
  - 0 erros, **0 avisos** (nenhuma linha `warning` no log).
- `cargo test --release --offline`:
  - `test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
  - mesma contagem de antes (40 passed, 0 failed).
- `cargo build --release --offline`:
  - `Finished \`release\` profile [optimized] target(s) in 6m 56s`
  - binário `target/release/ali-glass` recompilado (ELF 64-bit x86-64).

## Pendências

- Confirmação visual no Hyprland do usuário (renderização real do balão de
  tooltip e da nova proporção dos cartões não testada no sandbox).
- Estilo/cores do balão de tooltip são os padrões do Rune; personalização
  (fonte, padding, cor) não foi especificada nem implementada.
