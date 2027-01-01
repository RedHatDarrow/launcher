# Ali Glass — PROJECT STATUS 25

> **Tipo de documento:** snapshot de progresso (conforme `docs/WHAT.md`)  
> **Data:** 30/12/2026  
> **Especificação normativa:** `docs/ALI_GLASS_SPEC.md` versão 3.9

## 1. Escopo desta etapa

A pedido do usuário, separar a **aparência** (cores e opacidades) do restante da
configuração em **temas intercambiáveis** (`theme_day.toml` e `theme_night.toml`),
revisar o `config.toml` quanto a chaves obsoletas e migrar o arquivo de
configuração do usuário para o novo formato (com backup).

## 2. Alterações implementadas

- **`config/theme_day.toml`** (novo) — tema dia/claro: extrai de `default.toml`
  todas as chaves de tema (`[background]` color/opacity, `[sheet]`
  color/opacity/border_color/border_opacity, `[sheet.shadow]`
  color/opacity_per_layer, `[sheet.top_highlight]` color/opacity, `[colors]` e as
  cores/opacidades de `[ui.search|mode_switch|icons|cards|list|settings]`).
  Valores idênticos aos do `config.toml` anterior (comportamento visual preservado).
- **`config/theme_night.toml`** (novo) — tema noite/escuro: mesma estrutura de
  chaves, com vidro escuro (`sheet.color = #1E2126`), texto claro
  (`text_primary = #E8EAED`, `text_secondary = #9AA3AF`) e superfícies/bordas
  sutis. A pílula de seleção do modo ativo mantém o azul `#0A84FF`.
- **`config/default.toml`** — reescrito no **formato enxuto**: mantém o seletor
  `theme = "day"` e as configurações não-tema (launcher, backend, layer_shell,
  window_fallback, rendering, layout, animation e métricas de UI). As chaves de
  tema foram removidas; a geometria (incluindo `border_width`, `covers_output` e
  os parâmetros de `[sheet]`/`[sheet.shadow]`/`[sheet.top_highlight]`) permanece.
- **`src/config.rs`** — `AppConfig` ganha o campo `theme: String` (default
  `"day"`). Novos helpers `builtin_theme`, `parse_theme` e `load_theme_overlay`;
  `defaults()` e `load_or_create()` mesclam `default.toml` + o tema escolhido
  (o arquivo `theme_<nome>.toml` do usuário tem precedência sobre o embutido), e
  chaves explícitas do usuário vencem o tema. Na primeira execução o programa
  também copia `theme_day.toml`/`theme_night.toml` para a pasta de configuração
  (sem sobrescrever). Testes: `theme_selector_defaults_to_day`,
  `night_theme_overrides_day_values`, `both_builtin_themes_merge_and_validate`,
  `unknown_theme_is_rejected`, `inline_theme_key_overrides_overlay`.
- **`docs/ALI_GLASS_SPEC.md`** — 3.8 → **3.9**: nova seção **11.6 Arquivos de
  tema (day/night)**; atualiza 7.8, 11.2, o cabeçalho, o histórico e o resumo
  normativo.
- **Migração do usuário** — `$HOME/.config/ali-glass/` recebeu `config.toml`
  (novo formato enxuto) + `theme_day.toml` + `theme_night.toml` (dir `0700`,
  arquivos `0600`). Não havia `config.toml` anterior neste ambiente, portanto não
  houve backup a fazer; a lógica de migração faz backup (`config.toml.bak.<ts>`)
  quando um arquivo pré-existente é encontrado.

## 3. Revisão de obsolescência do `config.toml`

- **Legadas mantidas por compatibilidade** (aceitas e ignoradas, `deny_unknown_fields`
  não as rejeita): `[ui].subtitle` (o subtítulo espelha o rótulo do layout ativo),
  `[animation].easing` (`_legacy_easing`) e
  `[animation].content_follows_sheet_opacity`.
- **Sem uso detectado no código** mas mantidas para não quebrar configs existentes:
  `[background].covers_output` e `[layer_shell].events_transparent` (0 referências
  fora de `config.rs`). Foram preservadas de propósito; podem ser removidas do
  schema em uma etapa futura de limpeza com migração.
- Nenhuma outra chave obsoleta identificada.

## 4. Evidência

- Validação offline (Python `tomllib`): `default.toml` + cada tema cobrem
  exatamente o schema required de `src/config.rs`, sem chaves faltantes e sem
  chaves extras (compatível com `deny_unknown_fields`), para os temas day e night.
- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **40/40** testes passaram (incluindo os 5 novos de tema).
- `cargo build --release`: binário `target/release/ali-glass` recompilado.
- Arquivos de `$HOME/.config/ali-glass/` validados quanto a sintaxe TOML.
- Verificação visual no compositor do usuário pendente (sem display neste
  ambiente; `ydotool` não foi usado, conforme orientação do usuário).

## 5. Pendências

- Confirmar visualmente no Hyprland os temas day e night (trocar `theme` no
  `config.toml` e reiniciar o lançador).
- Decidir futuramente se `covers_output`/`events_transparent` saem do schema
  (requer migração para não quebrar configs antigas).
