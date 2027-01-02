# STATUS 79 — Subtítulo dos apps a ~3/4 do título (18px no padrão), sempre inteiro na escala recomendada

**Data:** 02/01/2027 · **Baseline normativa:** SPEC 3.53 (antes 3.52) · **Branch:** `launchos`

## Pedido

«no entanto, o tamanho dos subtítulos ainda está pequeno. O que me sugere?» → após análise das
medições reais, o usuário escolheu a **opção A**: proporção **3/4** (subtítulo padrão 16px → 18px).

## Contexto

Desde a SPEC 3.52 o texto secundário dos apps era `2/3` do rótulo principal arredondado à escada
par de inteiros. Com o título padrão em **24 px**, o secundário ficava em **16 px** — exato na
escada, mas visualmente pequeno ao lado do título. A sugestão aceita (opção A) é subir a
proporção para **3/4**, que dá **18 px** no padrão: ainda inteiro na escala recomendada,
proporcional ao ícone e nitidamente subordinado ao título (18 < 24).

### Por que 3/4

| Opção | Proporção | Subtítulo padrão | Efeito |
|---|---|---|---|
| **A (escolhida)** | 3/4 | **18px** | +2px, subordinado ao título (24), inteiro na escada |
| B | 5/6 | 20px | mais perto do título, hierarquia mais fraca |
| C | manter 2/3 | 16px | sem mudança de tamanho |

3/4 é o menor passo que realmente cresce o subtítulo preservando tudo que foi pedido até aqui
(inteiro, escada recomendada MDN/Material, proporcional ao ícone).

## Mudanças

### `src/ui.rs`

- `subtitle_font_size(main)` — helper puro: agora `main × 3/4` (antes `× 2/3`), arredondado ao
  **inteiro par mais próximo**, piso `MIN_SUBTITLE_FONT = 8`. O desvio do encaixe nunca excede
  2 px do 3/4 exato.
- `proportional_font_sizes(icon_size, âncora)` continua a devolver
  `(principal, subtitle_font_size(principal))` — a regra única vale para os quatro layouts.
- Nenhuma chave de configuração é alterada (o tamanho do secundário é derivado).
- Testes atualizados para a nova proporção:
  - `every_layout_shares_one_reference_typography`: secundário padrão 16 → **18**.
  - `fonts_scale_with_the_icon_size_like_the_icons_grid`: ícone 192 → secundário 32 → **36**.
  - `subtitle_is_always_an_integer_on_the_recommended_ladder`: desvio medido contra `main × 3/4`;
    o par de referência nos âncoras-padrão passa a 24 → **18**.

## Docs

- `docs/ALI_GLASS_SPEC.md` 3.52 → **3.53**: cabeçalho/Estado, seção 7.2, tabelas dos layouts
  (`[ui.cards]` descrição/categoria), listas de fontes derivadas dos três layouts e histórico.
- `config/default.toml`: comentário da derivação (`2/3` → `3/4`).
- Este snapshot.

## Verificação

| Verificação | Resultado |
|---|---|
| `cargo check --offline` | 0 erros, 0 avisos |
| `cargo test --offline --release` | **89 passed, 0 failed** |
| `cargo build --offline --release` | OK |
| Screenshot (SPEC 16.5) | **não executado** — ydotool proibido por padrão; capturar com `scripts/capture_states.py --only 02_cards_day,03_list_day,08_settings_day` |

## Pendente

- Validação visual por screenshot dos layouts com subtítulo (Cartões, Lista, Configurações).
- Backlog de produto em `docs/RELATORIO_DE_ERROS.md` (biblioteca real, pastas, etc.) — inalterado.