# Status 69 — Peso de ênfase medium (500) no lugar de semibold (600)

**Data:** 01/01/2027 · **SPEC:** 3.43 → 3.44 · **Branch:** rune-migration

## O que foi pedido

O usuário pediu que, em vez do peso 600 (semibold) usado como ênfase na
interface, fosse usado o peso **500** (medium).

## O que mudou

- `src/ui.rs`:
  - `label_font(size)` passa a `TextStyle::new(size, 500.0).family(Family::Named(UI_FONT))` — era 600.0. A família Inter Variable (3.43) permanece.
  - Comentário da política de peso atualizado (medium 500 no lugar de bold; nenhum peso ≥ 700 na interface).
  - Comentário do rótulo da grade ("LaunchOS label: medium weight…").
  - Teste `every_text_style_pins_inter_variable_and_never_uses_bold` atualizado: `label_font(16.0).weight == 500.0`.
- `docs/ALI_GLASS_SPEC.md`: versão 3.44; Estado, seção 7.2 (acabamento visual) e resumo normativo atualizados; linha de histórico 3.44 adicionada. As linhas de histórico 3.27/3.43 (que citam semibold/600) são registros históricos e permanecem inalteradas.

## O que NÃO mudou

- Família de fontes: Inter Variable em toda a interface (`UI_FONT`).
- Peso do corpo: 400 (`font`).
- Slots de família do `AppSpec` hospedeiro (`src/main.rs`).
- Geometria, cores, temas, camadas de configuração e demais características.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: suíte completa verde (inclui o teste de peso 500).
- `cargo build --offline --release`: OK.
- **Validação visual (SPEC 16.5):** pendente — ydotool proibido por padrão e
  nenhuma captura foi solicitada nesta rodada; a mudança é tipográfica e sutil.
  Para verificar: `scripts/capture_states.py --only 01_icons_day,08_settings_day`.