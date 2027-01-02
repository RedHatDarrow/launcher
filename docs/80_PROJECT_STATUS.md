# STATUS 80 — Grade de Ícones com 8 colunas por padrão (passo horizontal 2,42× → 2,39×)

**Data:** 02/01/2027 · **Baseline normativa:** SPEC 3.54 (antes 3.53) · **Branch:** `launchos`

## Pedido

«adicione mais uma coluna de ícones no layout 'Icons', por padrão» → a grade de Ícones passa de
**7 para 8 colunas por padrão**.

## Contexto

A folha num monitor 4K tem 3072 px de largura (80% de 3840) e padding interno de 10% por lado →
largura utilizável da grade = **2457,6 px**. Com o ícone padrão de **128 px** e o passo de
referência LaunchOS de **2,42×**, 8 colunas exigiriam 8 × 128 × 2,42 = **2478 px** — 20 px a mais
que a largura utilizável. O ajuste de encaixe (`fit_icon_size`) então reduziria as colunas de volta
a 7, tornando a mudança invisível. A única alavanca que preserva o tamanho de ícone escolhido pelo
usuário (128) é o passo horizontal.

## Mudanças

### `config/default.toml`

- `[ui.icons].columns`: `7` → **`8`**. O config do usuário não define `columns` (só exemplos
  comentados) e a camada de sessão não a grava — o default passa a valer sem migração.

### `src/ui.rs`

- `PITCH_H_FACTOR`: `2.42` → **`2.39`** (passo horizontal = ícone × 2,39). Com isso 8 colunas de
  ícone 128 medem 8 × 128 × 2,39 = **2447,4 px ≤ 2457,6 px** e cabem na folha com ~10 px de
  folga; o comentário da constante documenta o desvio da referência medida (2,42×).
- Novo teste `default_eight_column_grid_fits_at_the_default_icon_size`: na largura utilizável 4K
  (3072 × 0,8), `fit_icon_size(128, 8, …)` devolve `(128, 8)` — a oitava coluna não é mais
  reduzida pelo encaixe.
- Nenhuma chave de configuração é aposentada; `rows`, `grid_mode`, `icon_size` e
  `max_grid_width` inalterados. Os demais layouts (Cartões, Lista, Configurações) não usam
  `PITCH_H_FACTOR` e não mudam.

## Docs

- `docs/ALI_GLASS_SPEC.md` 3.53 → **3.54**: cabeçalho/Estado, histórico.
- Este snapshot.

## Verificação

| Verificação | Resultado |
|---|---|
| `cargo check --offline` | 0 erros, 0 avisos |
| `cargo test --offline --release` | **90 passed, 0 failed** (inclui o teste novo) |
| `cargo build --offline --release` | OK — binário release recompilado (default embutido via `include_str!`) |
| Screenshot (SPEC 16.5) | **não executado** — ydotool proibido por padrão; capturar com `scripts/capture_states.py --only 01_icons_day` |

## Pendente

- Validação visual por screenshot da grade de 8 colunas (SPEC 16.5).
- Backlog de produto em `docs/RELATORIO_DE_ERROS.md` (biblioteca real, pastas, etc.) — inalterado.