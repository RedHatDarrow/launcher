# Status 70 — Borda das superfícies de cartões reduzida pela metade

**Data:** 01/01/2027 · **SPEC:** 3.44 → 3.45 · **Branch:** rune-migration

## O que foi pedido

O usuário pediu que a borda das partes da interface que usam "cartões" — no tema
day aparece branca e está muito grossa — fosse **reduzida pela metade em todos os
lugares**, exceto na folha (a borda da folha permanece inalterada).

## O que mudou

- `config/default.toml` (embutido no executável via `include_str!`):
  - `[ui.cards].border_width` `1.0` → `0.5`
  - `[ui.list].border_width` `1.0` → `0.5`
  - `[ui.settings].border_width` `1.0` → `0.5`
  - These are the three "card" surfaces (layout Cartões, linhas de lista e cartões
    de configurações), lidos por `app_card`, `app_list_row` e `setting_card` em
    `src/ui.rs`. Cobre todos os lugares que usam cartões, como pedido.
- `docs/ALI_GLASS_SPEC.md`: versão 3.45; Estado atualizado; linha de histórico 3.45
  adicionada.

## O que NÃO mudou

- **Borda da folha** (`[sheet].border_width` = `1.2`) — explicitamente excluída pelo
  usuário ("não na folha").
- Bordas da barra de pesquisa (`[ui.search].border_width` = `1.0`), do
  `ViewModeSwitch` (`[ui.mode_switch].border_width` = `1.0`) e do tile de ícone
  (`[ui.icons].icon_border_width` = `1.0`) — não são superfícies de cartões.
- Cores, opacidades de borda, raio, sombras, geometria, temas, camadas de
  configuração e demais características.

## Verificação

- `cargo build --offline --release`: OK.
- `cargo test --offline --release`: 82 passed, 0 failed.
- Binário confirmado mais novo que `config/default.toml` e com os valores embutidos
  corretos (3× `border_width = 0.5`); a folha `1.2` permanece.
- **Validação visual (SPEC 16.5):** pendente — ydotool proibido por padrão e
  nenhuma captura foi solicitada nesta rodada. Para verificar:
  `scripts/capture_states.py --only 03_cards_day,05_list_day,08_settings_day`.