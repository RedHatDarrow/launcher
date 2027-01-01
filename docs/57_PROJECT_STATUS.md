# Status 57 — Pilha de configuração em três camadas (default / usuário / atual)

**Data:** 2027-01-02 · **Baseline:** SPEC 3.36 · **Escopo:** código (`src/`) + SPEC + config

## O que mudou

A configuração passou a ser uma **pilha de três camadas**, conforme pedido do usuário
(SPEC 3.36, seção 11.6 reordenada para "Arquivos de configuração e pilha de três
camadas", com 11.6.1 para os temas):

1. **Default (embutido)** — `config/default.toml` + temas embutidos no executável,
   carregados primeiro como baseline.
2. **Usuário** — `$XDG_CONFIG_HOME/ali-glass/` (fallback `~/.config/ali-glass/`),
   criado na primeira execução, editável pelo usuário, com **precedência sobre o
   default**.
3. **Sessão atual (current)** — `$XDG_STATE_HOME/ali-glass/` (fallback
   `~/.local/state/ali-glass/`; XDG Base Directory: estado que sobrevive entre
   invocações). O layout Configurações grava aqui as opções alteradas na sessão,
   com **precedência sobre a camada do usuário**.

### Requisito de cópia completa (item 4 do pedido)

Cada uma das três camadas mantém uma cópia de **todos** os arquivos de configuração
— `config.toml`, `theme_day.toml`, `theme_night.toml` (`src/layers.rs`,
`LAYER_FILES`). O semeamento nunca sobrescreve um arquivo existente e usa permissões
privadas (diretório `0700`, arquivo `0600`); gravações atômicas (temp + rename).

### Marcador de modificação + lápis de gravação (item 3 do pedido)

- Uma opção do layout Configurações muda → o valor é gravado na camada da sessão
  atual (`AppConfig::record_current`) e passa a valer imediatamente (precedência
  sobre o usuário).
- No layout Configurações, uma opção cuja camada atual difere do valor resolvido da
  camada do usuário (`AppConfig::is_setting_modified`) é marcada com uma **cor
  distinta de modificação** (chip âmbar `modified_chip_color`, em vez do azul padrão
  do valor).
- Ao lado do rótulo de valor (à direita do cartão), um **símbolo de gravação
  (lápis)** persiste aquela opção no `config.toml` do usuário
  (`AppConfig::save_setting_to_user`): o valor da sessão torna-se o default do
  usuário e a sobreposição temporária da camada atual é removida — o marcador
  desaparece e a escolha sobrevive como a própria do usuário.
- Opções registráveis: tema, estilo de grade de ícones e tamanho de ícone de cada
  layout (`icons`, `cards`, `list`, `settings`).

## Arquivos alterados

- **`src/layers.rs` (novo):** pilha de três camadas — `user_dir()`, `current_dir()`,
  `ensure_layer()` (semeia sem sobrescrever), `read_table()`, `set_key()` /
  `remove_key()` / `get_key()` (atômicos, `0600`), `write_private_file()`,
  `LAYER_FILES`.
- **`src/config.rs`:** `build()` mescla default → tema → config usuário → tema
  usuário → config atual → tema atual; campos `user_effective` (instantânea de
  comparação) e `current_overlay`; `is_setting_modified()`, `record_current()`,
  `save_setting_to_user()`; chaves `KEY_THEME`, `KEY_GRID_MODE`,
  `KEY_ICON_SIZE_{ICONS,CARDS,LIST,SETTINGS}` e `icon_size_key()`.
- **`src/main.rs`:** `toggle_theme`, `toggle_grid_mode` e `cycle_icon_size` gravam na
  camada atual via `record_current`; `persist_setting_to_user` recarrega após gravar.
- **`src/ui.rs`:** cartão de opção modificada ganha chip âmbar de modificação +
  botão-lápis ao lado do valor (ação → `persist_setting_to_user`).
- **`docs/ALI_GLASS_SPEC.md`:** 3.35 → 3.36 (seção 11.6 reordenada + 11.6.1, Estado,
  histórico, resumo normativo).

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **75/75** passaram (3 novos em `src/layers.rs`:
  `set_and_remove_keys_roundtrip`,
  `ensure_layer_seeds_missing_files_from_seed_dir_then_embedded`,
  `read_table_tolerates_missing_file`; `icon_sizes_roundtrip_and_override_configuration`
  em `src/state.rs`).
- `cargo build --offline --release`: OK (binário `target/release/ali-glass`).

## Validação visual (SPEC 16.5)

**Não verificada visualmente nesta sessão.** A verificação por screenshot exige
controlar a interface, e o ydotool está proibido desde 2027-01-01 (a IA não toma o
controle da interface). A confirmação visual do marcador de modificação (chip âmbar)
e do botão-lápis no layout Configurações cabe ao usuário ao reabrir o app.

## Pendente

- Confirmação visual pelo usuário do chip âmbar de modificação e do lápis de gravação.