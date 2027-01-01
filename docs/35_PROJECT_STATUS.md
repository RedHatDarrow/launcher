# Status 35 — Largura do cartão Settings derivada em runtime com mínimo físico via EDID

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.18.

## O que mudou

O usuário apontou que a largura do cartão do layout **Settings** não devia ser
independente da largura do cartão do layout **Cards** nem fixa: ela deve ocupar
**metade do tamanho disponível, em duas colunas**, e — se esse cartão ficasse
menor que um tamanho **mínimo de 3 polegadas** da tela (já descontada resolução
e escala) — a grade deve se **realinhar para uma única coluna**, com 1 cartão por
coluna.

Decisão de origem do mínimo: o app não depende de nenhum compositor/WM. O Rune
(`rune::Display`) expõe `name`, `size`, `scale` e `primary`, mas **não** expõe o
tamanho físico do painel; `hyprctl monitors` só existe no Hyprland. Portanto a
largura física real é lida do **kernel** via EDID (`/sys/class/drm/*/edid`,
bytes 0x15/0x16 = largura/altura em cm), o que funciona em **qualquer** Wayland.

- `src/screen.rs` (novo módulo):
  - `parse_physical_size(&[u8])` faz o parse do bloco-base EDID (valida header
    `00 FF FF FF FF FF FF 00`, exige ≥128 bytes e sizes não nulos).
  - `physical_size_cm(conn_hint)` varre `/sys/class/drm`, considera apenas
    conectores `connected`, casa o nome da saída (hint) com o conector e cai para
    o primeiro conector conectado com EDID utilizável; resultado cacheado em
    `OnceLock` (o EDID não muda durante a execução).
  - `connector_name` remove o prefixo `card{N}-` dividindo no **primeiro** hífen
    (o nome do conector pode conter hífens, ex. `HDMI-A-1`).
  - `min_width_for_inches(inches, logical_width, physical_cm)` converte o mínimo
    físico para pixels lógicos da saída: `inches * logical_width /
    physical_inches`. Como `logical_width` já está no espaço lógico (escala do
    compositor embutida), "3 polegadas" correspondem a 3 polegadas físicas reais
    em qualquer DPI/escala. `settings_min_width_px` é a fachada usada pela UI e
    devolve `None` quando o kernel não reporta tamanho físico (aí a grade
    permanece em duas colunas).
- `src/main.rs`:
  - `State` ganha `output_name: Option<String>`, preenchido a partir de
    `rune::displays()` (saída primária) tanto no modo overlay quanto no fallback
    de janela.
  - `sheet()` calcula a largura de conteúdo **assentada** (geometria final, para
    a grade não refluir durante a animação de entrada) e passa
    `min_card_px = screen::settings_min_width_px(...)` para `app_presentation`.
- `src/ui.rs`:
  - `app_presentation` e `settings_view` recebem `content_width` e
    `min_card_px`. `settings_view` decide o número de colunas em runtime:
    `per_card = (content_width - gap*(columns-1))/columns`; se `columns > 1` e
    `per_card < min_card_px`, colapsa para **1 coluna** (cartão em largura total);
    caso contrário mantém `columns` (largura = metade do conteúdo). O cartão do
    tema interativo e a estrutura (ícone + título + descrição + chip) foram
    preservados.
- `src/config.rs` + `config/default.toml`: nova chave `[ui.settings].min_card_width_inches`
  (default `3.0`, validada como positiva). A chave `[ui.settings].card_width` fica
  **DEPRECATED/ignored** (mantida só para configs anteriores continuarem a ser
  lidas). Teste `settings_layout_defaults_to_a_two_column_card_grid` estendido
  para asserts de `min_card_width_inches == 3.0`.
- Testes novos em `src/screen.rs`: parse do EDID (sizes válidos, rejeição de
  blocos curtos/zero), `connector_name` (primeiro hífen), escala do mínimo com
  polegadas e resolução, entradas degeneradas (nunca colapsam para 0/inf em
  entradas válidas) e `real_system_reports_a_positive_size` (assert + print em
  hardware real; no-op em caixa headless).
- SPEC 3.17 → 3.18: seção 7.2 (política de largura/coluna do layout Configurações),
  seção 11.5 (`[ui.settings]`), resumo normativo, cabeçalho e histórico.

Inalterados: os demais layouts, o cartão de tema interativo, os ícones do
`ViewModeSwitch`, os atalhos Alt+1..4 / Ctrl+, e o mecanismo de temas.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 47/47 passando (41 anteriores + 6 novos de `screen.rs`).
- EDID confirmado no hardware do usuário: `physical_size_cm(None) = Some((160.0,
  90.0))` cm, igual a `hyprctl monitors` (1600×900 mm). Num painel 4K (3840 px
  lógicos) o mínimo de 3" resulta em ~183 px, então a grade permanece em duas
  colunas (esperado); colapsa para uma coluna apenas em telas menores/mais
  escaladas em que a metade do conteúdo fique abaixo desse mínimo.
- `cargo build --release`: OK — binário `target/release/ali-glass` recompilado.
- Confirmação visual no Hyprland do usuário pendente (sem display no sandbox;
  `ydotool` não usado, conforme orientação do usuário).