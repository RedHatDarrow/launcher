# Status 68 — Inter Variable em toda a interface; semibold no lugar de bold

**Data:** 02/01/2027 · **Branch:** `launchos` · **SPEC:** 3.42 → **3.43**

## Alterações pedidas

1. **Inter Variable para toda a interface:** todo o texto da interface passa a
   usar a família **Inter Variable** (instalada no sistema — `fc-list` mostra a
   família "Inter Variable" com 20 estilos, Thin…Black + itálicos).
2. **Semibold no lugar de bold:** onde o design usaria **bold**, usa-se
   **semibold (600)**. Nenhum peso ≥ 700 existe na interface.

## Diagnóstico

O slot de família padrão do `AppSpec` do Rune é `("Inter", "ui-monospace")` e
`fc-match "Inter"` resolve para **Noto Sans** neste sistema (só "Inter
Variable" está instalado, não "Inter") — ou seja, a interface vinha renderizando
em Noto Sans por fallback, nunca em Inter. Além disso, todos os `TextStyle` do
app usavam `Family::Sans` (slot padrão), sem família explícita.

## Implementação

- `src/ui.rs`:
  - Nova constante `pub UI_FONT: &str = "Inter Variable"`.
  - `font(size)` (corpo, peso 400) e `label_font(size)` (ênfase, peso 600)
    passam a fixar `.family(Family::Named(UI_FONT))` — todos os textos do app
    (título, subtítulo, barra de pesquisa, rótulos da grade, cartões, lista,
    cartões de configurações, estados vazios) usam Inter Variable.
  - **Política de peso documentada no código:** semibold (600) é o peso de
    ênfase usado onde bold seria usado; auditoria confirmou que nenhum peso
    ≥ 700 existia antes (única ênfase era `label_font` = 600).
  - Teste novo `every_text_style_pins_inter_variable_and_never_uses_bold`
    (ambos os estilos fixam `Family::Named("Inter Variable")`; pesos 400/600).
- `src/main.rs`: os slots de família do `AppSpec` passam a
  `("Inter Variable", "ui-monospace")` no hospedeiro do overlay (`run_overlay`)
  e no fallback em janela (`spec`). Os overlays herdam os slots do hospedeiro
  (`OverlayDefaults::from_spec` em `rune-host`), então os textos desenhados pelo
  host (tooltips `.help()`, placeholder do campo de pesquisa) também usam
  Inter Variable.
- `docs/ALI_GLASS_SPEC.md` 3.42 → **3.43**: seção 7.2 (acabamento visual),
  Estado do cabeçalho, histórico e resumo normativo.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **82 passed, 0 failed** (81 anteriores + 1
  novo).
- `cargo build --offline --release`: OK (binário `target/release/ali-glass`).
- **SPEC 16.5 (screenshot): validação visual pendente** — a captura exige
  tomar controle da interface; ydotool é proibido por padrão desde 2027-01-01
  e o usuário não pediu captura nesta rodada. A mudança é de família de fonte
  (não de geometria/cor); os estados afetados são todos os que contêm texto.
  Capturas de avaliação: `scripts/capture_states.py --only 01_icons_day,08_settings_day,10_search_longtext`
  (o script avisa via `notify-send` e espera antes de tomar controle).