# Status 27 — Botão interativo de tema no modo Configurações

**Data:** 2026-12-30
**Escopo:** código (`src/config.rs`, `src/main.rs`, `src/ui.rs`), SPEC 3.9 → 3.10, documentação.

## Implementação

O modo Configurações (`settings`) ganha um botão interativo que alterna o tema
ativo entre "day" e "night" em tempo de execução.

### `src/config.rs`

- Novo método público `AppConfig::reload_with_theme(theme: &str) -> Result<Self, String>`:
  lê o arquivo `config.toml` existente (sem criação), carrega a sobreposição do
  tema indicado (`load_theme_overlay`), mescla defaults + tema + config do usuário,
  desserializa, valida e retorna um novo `AppConfig` com `theme` definido.
  Diferente de `load_or_create`, não cria arquivos nem diretórios.

### `src/main.rs`

- Campo `theme: String` adicionado a `State`, inicializado a partir de
  `config.theme` na criação do estado.
- Novo método `State::toggle_theme(&mut self)`: alterna entre "day" e "night",
  chama `AppConfig::reload_with_theme(next)`, substitui `self.config` e
  `self.theme` em caso de sucesso; em caso de erro, loga em stderr e mantém
  o estado anterior.

### `src/ui.rs`

- A entrada estática "Theme" de `DEMO_SETTINGS` foi removida.
- Novo parâmetro `theme: &str` em `settings_view`.
- Nova função `theme_toggle_row`: idêntica visualmente a `setting_row` (ícone +
  título + descrição + chip de valor), mas o chip é um botão `on_press` que
  chama `s.toggle_theme()`. O ícone muda entre ☀ (day) e ☽ (night); o rótulo
  mostra "Day" ou "Night" conforme o tema ativo.
- A linha de tema é renderizada primeiro, seguida pelas demais entradas de
  `DEMO_SETTINGS`.

### Comportamento

- Ao clicar no botão, todas as cores e opacidades da interface mudam
  imediatamente (a view lê de `state.config` a cada quadro).
- A escolha por este botão **não é persistida em disco**: o valor de `theme`
  no `config.toml` permanece inalterado e será usado na próxima inicialização.
- Se o recarregamento falhar (arquivo removido, TOML inválido), o estado
  anterior é mantido e o erro é logado em stderr.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 40 passed, 0 failed.
- `cargo build --release`: OK — binário `target/release/ali-glass` recompilado.

## Pendências

- Confirmação visual no Hyprland do usuário (não testado no sandbox).
- Persistência da escolha de tema em disco (a pedido futuro, se necessário).