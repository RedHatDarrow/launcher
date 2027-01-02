# STATUS 77 — Símbolo a 50% do ícone e centralizado + rótulos em peso normal (400)

**Data:** 02/01/2027 · **Baseline normativa:** SPEC 3.51 (antes 3.50) · **Branch:** `launchos`

## Pedido

1. «faça com que os símbolos no meio dos ícones tenham 50% da altura total dos ícones, e que sejam perfeitamente centralizados»
2. «passe a fonte do layout 'Icones', de semibold(500) para normal(400)»

## Causa raiz do desalinhamento

`Text` no Rune, **sem** `align`, não ocupa a largura toda da célula: a caixa do texto fica do tamanho do glifo. Como o
glifo era um `Text` de largura variável dentro de um `Row` centrado por fórmula aritmética (`(icon − glyph) / 2`),
qualquer estimativa errada de largura (o glifo é um caractere de fonte variável) deslocava o símbolo do centro. A
correção estrutural passa a ser geométrica, não aritmética.

## Mudanças

### `src/ui.rs`

- `tile_glyph_size(icon_size)` — helper puro: `icon_size / 2` (50% da altura do ícone; 64 px no ícone padrão 128,
  48 px nos cartões 96, 40 px em Lista/Configurações 80).
- `tile_glyph(glyph, icon_size, color)` reescrito: o glifo vive numa **caixa quadrada que cresce com ele e é
  centrada no tile** (`col().size(size, size).center()`), a mesma regra do engrenaje de Configurações que já era
  aprovado. O centrado passa a ser **geométrico nos dois eixos**, garantido pela caixa — não pela largura estimada do
  glifo.
- Removida a aritmética antiga de posicionamento do glifo (subtração `(icon − glyph) / 2` e caixas por layout).
- peso único de texto → **400** (`font` em `src/ui.rs`; Inter Variable regular em todos os rótulos, nenhum estilo ≥ 500).
- Testes: `tile_symbol_is_half_the_icon_and_centred` (novo) cobre `tile_glyph_size` em 128/96/80 e o tamanho efetivo
  do estilo do glifo;
  `every_text_style_pins_inter_variable_and_never_uses_bold` passou a exigir peso **exatamente 400** (família e
  «nenhum peso ≥ 700» mantidos).

### `src/config.rs` + `config/default.toml`

- **Quatro chaves aposentadas:** `placeholder_glyph_size` (`[ui.icons]` e `[ui.list]`), `glyph_scale` (`[ui.cards]`) e
  `glyph_size` (`[ui.settings]`) — removidas dos structs e do default, listadas em `RETIRED_KEYS` (configs existentes
  continuam a carregar; as chaves são descartadas na carga).
- `disclosure_glyph_size` de `[ui.list]` **permanece**: é o glifo de expansão (`›`) da linha da Lista, não o símbolo do tile.
- `config/default.toml`: chaves removidas, com comentário explicando a derivação (símbolo = 50% do ícone, centralizado).
- Teste `retired_keys_are_dropped_without_rejecting_existing_configs` cobre as quatro novas.

### Docs

- `docs/ALI_GLASS_SPEC.md` 3.50 → **3.51**: cabeçalho/Estado, seção 7.2 (símbolo 50% + centrado + política de peso),
  lista `[ui.icons]`, resumo normativo e histórico.
- Este snapshot.

## Verificação

| Verificação | Resultado |
|---|---|
| `cargo build --offline --release` | OK (2m24s, 0 erros/avisos) |
| `cargo test --offline --release` | **88 passed, 0 failed** |
| `grep 500.0 src/ui.rs` | apenas o peso de sombra/raio não tipográficos; nenhum peso de texto 500 |
| `grep placeholder_glyph_size\|glyph_scale\|disclosure_glyph_size src/` | só `RETIRED_KEYS` |
| Screenshot (SPEC 16.5) | **não executado** — ydotool proibido por padrão; capturar com `scripts/capture_states.py --only 01_icons_day,02_cards_day,03_list_day` |

## Pendente

- Validação visual por screenshot dos quatro layouts (Símbolo 50%/centrado e rótulos em 400).
- Backlog de produto em `docs/RELATORIO_DE_ERROS.md` (biblioteca real, pastas, etc.) — inalterado.