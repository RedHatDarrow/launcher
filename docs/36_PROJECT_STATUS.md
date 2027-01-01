# Status 36 — Contingência sem dados do monitor: 10% da tela como limite de colapso

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.19.

## O que mudou

A pedido do usuário: quando **não há dados do monitor** (o kernel não reporta
tamanho físico — sem EDID válido ou sysfs ilegível), o limite de colapso da grade
do layout **Settings** não fica mais sem verificação; passa a ser **10% da
largura da tela**. Se o cartão de duas colunas (metade do conteúdo disponível)
ficar abaixo desse valor, a grade colapsa para uma coluna única em largura total.

- `src/screen.rs`:
  - `fallback_min_width_px(fraction, logical_width)` — limite de contingência:
    `fraction * logical_width`; fração ≤ 0/inválida ou largura degenerada devolvem
    `0.0` (limite desativado → a grade nunca colapsa).
  - `effective_min_width_px(inches, logical_width, physical_cm, fraction)` — usa o
    mínimo físico quando há EDID; caso contrário o limite de contingência.
  - `settings_min_width_px` passa a receber `fraction` e a devolver `f32` (em vez
    de `Option<f32>`): mínimo efetivo em pixels lógicos, físico ou contingência.
- `src/config.rs` + `config/default.toml`: nova chave
  `[ui.settings].min_card_width_fallback_fraction` (default `0.10`, validada em
  0.0–1.0; `0` desativa a contingência). Configs existentes herdam o default pela
  mesclagem em memória (nenhuma migração no arquivo do usuário é necessária).
- `src/main.rs`: `sheet()` passa a fração da config para
  `screen::settings_min_width_px`.
- `src/ui.rs`: `app_presentation`/`settings_view` recebem `min_card_px: f32`
  (não mais `Option`); o colapso é `per_card < min_card_px` sem ramificação de
  `None`. Comentários das políticas (SPEC 7.2) atualizados.
- Testes novos em `src/screen.rs`:
  `fallback_is_a_fraction_of_the_screen_width` (0.10 × 1920 = 192; fração 0/
  negativa/NaN e largura ≤ 0 → 0.0) e
  `effective_minimum_prefers_edid_and_falls_back_to_fraction` (EDID vence; sem
  EDID usa a fração; fração 0 desativa). Assert de default `0.10` adicionado em
  `settings_layout_defaults_to_a_two_column_card_grid`.
- SPEC 3.18 → 3.19: seção 7.2 (regra de contingência), seção 11.5
  (`[ui.settings]`), resumo normativo, cabeçalho e histórico.

Inalterados: a leitura do EDID (caminho físico), o mínimo de `3` polegadas quando
há dados do monitor, os demais layouts, o cartão de tema interativo e os atalhos.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **49/49** passando (47 anteriores + 2 novos).
- `cargo build --offline --release`: OK — binário `target/release/ali-glass`
  recompilado.
- Comportamento esperado: com EDID (hardware do usuário: 160×90 cm) o mínimo
  físico de 3" continua valendo (~183 px num painel 4K → duas colunas); sem EDID,
  o limite passa a ser 10% da largura lógica da tela (ex.: 1920 px → 192 px).
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).