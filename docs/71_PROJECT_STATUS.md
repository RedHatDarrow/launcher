# Status 71 — Tamanhos padrão de ícone do default embutido

**Data:** 01/01/2027 · **SPEC:** 3.45 → 3.46 · **Branch:** rune-migration

## O que foi pedido

O usuário pediu para tornar **o padrão do aplicativo** os tamanhos de ícone que
estão configurados no config do usuário atual (`~/.config/ali-glass/config.toml`).

## O que mudou

- `config/default.toml` (embutido no executável via `include_str!`):
  - `[ui.icons].icon_size` `0.0` (automático) → `128.0`
  - `[ui.cards].icon_size` `52.0` → `96.0`
  - `[ui.list].icon_size` `38.0` → `80.0`
  - `[ui.settings].icon_size` `38.0` → `80.0`
  - Valores idênticos aos que o usuário já tinha no seu config; o comentário do
    bloco `[ui.icons]` foi corrigido para refletir a semântica autoritativa da
    chave (SPEC 3.31), que estava redigida como "caps".
- `docs/ALI_GLASS_SPEC.md`: versão 3.46; Estado atualizado; linha de histórico
  3.46 adicionada; resumo normativo menciona o novo padrão (128).

## O que NÃO mudou

- **Semântica das chaves:** valores positivos continuam autoritativos
  (`fit_icon_size` — ícone exato no preset, colunas se ajustam para caber) e
  `0` continua sendo o modo automático nas proporções da referência LaunchOS.
  Nenhum código mudou.
- Config do usuário (`~/.config/ali-glass/`): **não foi tocado** — as chaves que
  ele já possui ficam redundantes (mesmos valores) e seguem valem por precedência;
  removê-las é opcional e cabe ao usuário (a pilha de camadas resolve igual).
- Camada de sessão (`~/.local/state/ali-glass/`): continua apenas com a diferença
  (stub vazio); nenhum valor precisa migrar.
- Ciclo do cartão de Configurações (Auto + 32–256, passo 16), temas, demais
  chaves e a geometria: inalterados.

## Verificação

- `cargo check --offline --release`: OK.
- `cargo test --offline --release`: 82 passed, 0 failed.
- `cargo build --offline --release`: OK (binário mais novo que
  `config/default.toml`).
- **Validação visual (SPEC 16.5):** pendente — ydotool proibido por padrão e
  nenhuma captura foi solicitada nesta rodada. Para verificar:
  `python3 scripts/capture_states.py --only 01_icons_day,03_cards_day,04_list_day,07_settings_day`.