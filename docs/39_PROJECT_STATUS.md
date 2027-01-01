# Status 39 — Settings não vale como último layout usado

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.22.

## O que mudou

A pedido do usuário: "obviamente, o layout 'Settings' não vale como último
layout usado. somente os layouts que apresentam os programas." O estado de
sessão (`state.toml`, seção 11.7 da SPEC) passa a registrar **somente
layouts de apresentação** (`icons`, `cards`, `list`) como último layout usado;
o layout Configurações (`settings`) é um painel de configuração e nunca
atualiza `last_view_mode`.

- **`src/ui.rs`:** novo `ViewMode::is_presentation_layout()` — `true` para
  `icons`/`cards`/`list`, `false` para `settings`.
- **`src/state.rs`:**
  - `valid_view_mode` deixa de aceitar `settings`: um `state.toml` gravado por
    build anterior com `last_view_mode = "settings"` é ignorado na carga
    (a chave é tratada como inválida; o `default_view` do `config.toml`
    permanece em vigor).
  - `UiState::new` passa a receber `Option<&str>`: sem layout de apresentação
    algum, a chave `last_view_mode` é omitida do arquivo (o tema continua a
    ser gravado).
  - Teste novo `settings_never_counts_as_last_layout`: gravação sem layout
    omite a chave; estado legado com `settings` é ignorado em `apply_session`.
- **`src/main.rs`:**
  - `State` ganha `last_presentation_layout: Option<&'static str>`, semeado na
    inicialização a partir do layout inicial (apenas se for de apresentação).
  - `set_view_mode` só atualiza `last_presentation_layout` para layouts de
    apresentação — abrir Configurações preserva o último layout de
    apresentação gravado; o tema continua a ser persistido em qualquer troca.
  - `persist_session` grava `last_presentation_layout` (antes gravava o layout
    atual, inclusive `settings`).
- **Migração do estado do usuário** (`~/.local/state/ali-glass/`): o
  `state.toml` real continha o valor legado `last_view_mode = "settings"`
  (gravado pela build anterior a esta mudança). Backup
  `state.toml.bak.20261230-231448` (0600) e o arquivo foi reescrito sem a
  chave legada, preservando `active_theme = "night"` (0600, dir 0700). Sem a
  limpeza o loader já ignoraria o valor legado, mas o arquivo fica coerente
  com o schema vigente.
- **Docs:** `docs/ALI_GLASS_SPEC.md` 3.21 → **3.22** — seção 11.7 (regra de
  exclusão + schema), seção 11.5/`[ui].default_view` (comentário), resumo
  normativo, estado da seção 0 e linha de histórico.

## Evidência

- `cargo test --release`: **55/55** passaram (54 anteriores +
  `settings_never_counts_as_last_layout`).
- `cargo build --release`: OK, sem avisos.
- Carga do estado legado: coberta pelo teste `settings_never_counts_as_last_layout`
  (`apply_session` com `last_view_mode = "settings"` mantém `default_view`
  inalterado).

## Pendências

- Confirmação visual no Hyprland do usuário (não testado em runtime: abrir
  Configurações, trocar para Cards, fechar e reabrir — deve reabrir em Cards,
  não em Settings). `ydotool` não foi usado, conforme orientação do usuário.