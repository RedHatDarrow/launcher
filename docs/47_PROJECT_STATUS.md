# Status 47 — Barra de pesquisa: primeira posição centralizada, texto centralizado e lupa vetorial

**Data:** 2027-01-02 · **Spec normativa:** 3.28 → **3.29** · **Build:** release, sem logs de depuração

## 1. Objeto desta rodada

Três pedidos do usuário sobre a barra de pesquisa (HeaderLayer):

1. mover a barra de pesquisa para a **primeira linha**, **ao meio** — entre o
   título (à esquerda) e os ícones de layout/`ViewModeSwitch` (à direita);
2. **centralizar o texto interno** do campo de pesquisa;
3. o ícone esquerdo deveria ser uma **lupa** — o desenho atual era apenas um
   círculo simples, o que não comunica "lupa".

## 2. Alterações

### `src/ui.rs`

- **`app_header`**: o `HeaderLayer` passa a ser **uma única linha** com três
  zonas: título/subtítulo à esquerda (`col().grow(1.0)`), pílula de pesquisa ao
  meio e `ViewModeSwitch` à direita (`col().grow(1.0).items_end()`). As duas
  zonas com `grow(1.0)` dividem igualmente o espaço restante, então a pílula
  fica centrada na linha, entre o título e o seletor de modo.
- **`search_field`**: o `text_input` recebe `.align(Align::Center)` — conteúdo
  digitado **e** placeholder são alinhados ao centro da pílula (API confirmada no
  rev pinado do Rune: `El::align`, "Align text horizontally inside text
  elements only (`text(..)`, `rich(..)`, `text_input(..)`)").
- **`loupe`**: reimplementada como desenho vetorial — anel da lente (dois arcos
  semicirculares, centro 10,10 raio 6 num view box 24×24) + cabo diagonal com
  terminais arredondados (`Shape::stroke_svg`, `LineCap::Round`, largura 2.2),
  esticado ao tamanho do elemento via `view_box`. O círculo simples com borda
  foi removido. Imports novos: `Align`, `LineCap`, `Shape`, `canvas`.

### Documentação

- `docs/ALI_GLASS_SPEC.md`: **3.28 → 3.29** — árvore de referência da seção 4
  (`HeaderLayer` como uma linha: Title à esquerda · Search ao meio ·
  ViewModeSwitch à direita), seção 7.6 (primeira linha ao meio, texto
  centralizado, lupa vetorial), cabeçalho/Estado e histórico.
- Nenhuma chave de configuração nova; temas, atalhos, persistência e geometria
  inalterados.

## 3. Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 70/70 passaram.
- `cargo build --release`: OK (binário `target/release/ali-glass` recompilado).

## 4. Pendências

- Confirmação visual no Hyprland do usuário (posição/centralização da pílula e
  desenho da lupa) — `ydotool` não usado, conforme orientação do usuário.