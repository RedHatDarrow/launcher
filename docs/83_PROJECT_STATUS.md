# Status do projeto — 83 (SPEC 3.57)

**Data:** 02/01/2027 · **Branch:** `launchos` · **SPEC:** 3.57

## Ajuste: centralização exata do ícone de layout no modo Minimalista

Pedido do usuário: «o ícone de layout no modo minimalista está deslocado um pouco à direita do que o ícone de pesquisa no modo normal. o ícone de layout, no modo minimalista, está com a proporção/tamanho correto. mas deve ser centralizado, exatamente ao centro, da posição do ícone de pesquisa, do modo normal.»

### Causa

A caixa do botão esquerdo do modo Minimalista era um quadrado `SEARCH_SIDE_BUTTON × SEARCH_SIDE_BUTTON` (~28px) com o glifo (~18px) centralizado dentro; o desenho acabava empurrado `(side − glyph)/2 ≈ 5px` à direita do ponto onde a lupa fica no modo normal (caixa do tamanho do glifo). A proporção do glifo (÷ 1,45) já estava correta e foi mantida.

### Correção

- `src/ui.rs`: nova função pura `search_side_box(glyph, side) -> (glyph, side)` — a caixa do botão mantém a **altura** da caixa de botão lateral (a altura da barra permanece idêntica nos dois modos, SPEC 3.56) mas sua **largura passa a ser a do glifo**; como `.center()` do Rune centraliza nos dois eixos (API verificada no checkout vendorizado `rune-el`), o centro do glifo cai no mesmo ponto do centro da lupa do modo normal.
- Teste novo `minimalist_left_button_centres_the_glyph_on_the_loupe` (largura = glifo, altura = caixa lateral, centros coincidentes).

### Verificação

- `cargo test --quiet`: **95/95** aprovados.
- `cargo build --release`: OK; binário mais novo que as fontes.
- SPEC 3.56 → 3.57 (seção 7.6, Estado, histórico).
- Validação visual por screenshot (SPEC 16.5): não executada — ydotool proibido por padrão; capturar com `scripts/capture_states.py --only 01_icons_day` com `minimalist = true`.