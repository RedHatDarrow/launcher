# Ali Glass — Project Status 22

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.6
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** O ícone do modo Cartões no `ViewModeSwitch` passa a ser uma pilha de retângulos arredondados (um cartão sobre o outro), em vez de um glifo único.

---

## 1. Solicitação do usuário

"tente encontrar um ícone para o layout 'Cards' com mais de um retângulo, um em
cima do outro. o ícone atual só tem 1 retângulo o que não passa o significado de
cartões muito bem."

## 2. Causa raiz

O `ViewModeSwitch` desenhava cada layout com um único glifo de texto
(`ViewMode::glyph()` em `src/ui.rs`). O modo Cartões usava `▭` (U+25AD, *wide
rectangle*), um único retângulo, que não comunica "cartões" no plural. Não
existe um caractere Unicode monocromático limpo que represente "vários
retângulos empilhados" coberto pelas fontes de sistema, então a troca não se
resolve apenas apontando `glyph()` para outro code point.

## 3. O que foi feito

### `src/ui.rs`

- Nova função `cards_stack(color, icon_size)`: desenha **três retângulos
  arredondados empilhados verticalmente** (um cartão sobre o outro) com
  primitivas do Rune (`el().size().radius().fill()` dentro de um `col()` com
  `gap`), em vez de um glifo. Mantém-se monocromática e independente de fonte,
  igual aos demais ícones do seletor, e herda a cor/inversão do modo ativo.
  Proporções: `card_w = 0.72·icon_size`, `card_h = 0.22·icon_size`,
  `gap = 0.11·icon_size`, raio `0.34·card_h`.
- Nova função `mode_icon(mode, color, opacity, icon_size)`: ponto único que
  escolhe o desenho de cada botão — `Cards` usa `cards_stack`, os demais modes
  continuam com `txt(mode.glyph(), …)`.
- `make_button` passa a chamar `mode_icon(...)` no lugar de `txt(mode.glyph(),
  …)` direto.
- `ViewMode::glyph()` permanece como mapeamento de fallback textual; o ramo
  `Cards` continua definido mas não é mais o caminho de renderização do
  seletor (a UI desenha a pilha). Ícones, Lista e Configurações seguem com
  glifos de texto.

### `docs/ALI_GLASS_SPEC.md` — 3.5 → 3.6

- Seção 7.2: documenta que o ícone de Cartões é uma pilha de retângulos
  arredondados composta por primitivas (não um glifo único), monocromática e
  independente de fonte, herdando a cor/inversão do seletor ativo; os demais
  modos continuam com glifos.
- Cabeçalho (versão + estado) e histórico (entrada 3.6) atualizados.

## 4. Evidência

| Verificação | Resultado |
|---|---|
| `cargo check` | 0 erros, 0 avisos |
| `cargo test --release` | 35 passed, 0 failed |
| `cargo build --release` | OK — `target/release/ali-glass` reconstruído (ELF x86-64, 22:43) |

Ambiente: o sandbox do verificador não tem rede nem cache do Cargo, por isso a
obtenção da dependência `rune` pinada por `rev` e a compilação exigiram acesso
de rede escalonado nesta execução.

## 5. Pendências

- Nenhuma para este milestone. Confirmação visual final no Hyprland do usuário
  (a pilha de retângulos deve aparecer no botão Cartões do seletor, com a mesma
  cor/inversão dos demais ícones). Ajustes finos de quantidade/proporção de
  cartões podem ser pedidos após a inspeção visual.