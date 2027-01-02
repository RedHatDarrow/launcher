# Status 73 — proporção do rótulo do ícone em inteiros + chave morta `label_font_size` removida (SPEC 3.47)

**Data:** 02/01/2027 · **Branch:** `launchos` · **Baseline:** SPEC 3.47

## Pedido do usuário

1. Manter a proporção rótulo ↔ ícone (rótulo derivado do tamanho do ícone) e **remover a chave morta `label_font_size`** para não enganar.
2. Melhorar a proporção: **o tamanho do rótulo não deve terminar em número fracionário**; pesquisar na internet os valores de tamanho de fonte mais recomendados (que mantêm a proporção/forma da fonte) e escalar a proporção para o valor recomendado mais próximo.

## Pesquisa (valores de fonte recomendados)

- **MDN Web Docs — `font-size`:** o tamanho base padrão dos navegadores é **16px**; em sistemas de design os valores seguem uma escala de **inteiros** (base 16, passos usuais **12 / 14 / 16 / 18 / 20 / 24**). Material/Apple seguem o mesmo padrão de passos inteiros (Material 3: 12/14/16/22/24; Apple: 13/17/20).
- **Decisão:** proporção **3/16 = 0,1875**. Todos os presets de ícone (32…256) são múltiplos de 16, então `rótulo = 0,1875 × ícone` resulta em **inteiro exato** em todos eles: 6, 9, 12, 15, 18, 21, **24**, 27, 30, 33, 36, 39, 42, 45, 48 px. No ícone padrão **128** o rótulo é **24px** — um dos valores de fonte mais recomendados. O piso de legibilidade (10px) permanece para ícones pequenos (< 54px). 0,1875 é ~7% maior que 0,175, mantendo a forma/proporção da fonte.

## Alterações

| Arquivo | Mudança |
|---|---|
| `src/ui.rs` | `LABEL_FACTOR` `0.175` → `0.1875` (3/16) + comentário normatizando (rótulo inteiro em todos os presets, 24px no padrão 128). |
| `src/config.rs` | Campo `label_font_size` removido de `IconsUiConfig` + entrada de validação removida; `["ui","icons","label_font_size"]` adicionado a `RETIRED_KEYS` (configs existentes continuam a carregar — a chave é descartada na carga, sem erro de `deny_unknown_fields`). |
| `config/default.toml` | Linha `label_font_size = 13.0` removida de `[ui.icons]`. |
| `docs/ALI_GLASS_SPEC.md` | 3.45 → **3.47** (linha de versão realinhada; Estado; seção 7.2 com a regra da proporção; lista `[ui.icons]` sem "fonte do rótulo" + nota de derivação; histórico 3.47). |
| `docs/73_PROJECT_STATUS.md` | Este snapshot. |

Config do usuário: **intocada** (o caminho real `/home/rhd/.config/ali-glass` não está acessível neste sandbox; a aposentadoria via `RETIRED_KEYS` garante que um `config.toml` que ainda carregue `label_font_size` continue a carregar). Camadas default/usuário/sessão: nenhuma migração necessária (a chave saiu do default; a sessão só guarda diferenças e não usa a chave).

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: 82/82 (nenhum teste referenciava a chave removida).
- `cargo build --offline --release`: OK; binário release recompilado.
- `grep -rn label_font_size src/ config/`: nenhuma ocorrência fora de `src/config.rs` (`RETIRED_KEYS`) e do histórico da SPEC.
- **SPEC 16.5 (validação visual por screenshot):** não executada nesta rodada — ydotool proibido por padrão (memória do projeto) e sem pedido de captura; mudança puramente tipográfica/proporcional, sem alteração de temas, geometria ou camadas. Captura opcional: `scripts/capture_states.py --only 01_icons_day,08_settings_day`.

## Pendente

- Validação visual do rótulo (24px no padrão 128) por screenshot — pendente de captura do usuário ou de autorização.
- Relatório de erros existente permanece como backlog de produto (biblioteca real, pastas, etc.).