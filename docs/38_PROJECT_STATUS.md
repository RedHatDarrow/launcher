# Status 38 — Estado da interface da sessão (XDG_STATE_HOME)

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.21.

## O que mudou

A pedido do usuário, com pesquisa nas especificações XDG: o lançador passa a
persistir as escolhas de interface que atravessam sessões — **o último layout de
apresentação aberto** e **o tema ativo** — em um arquivo de estado separado do
`config.toml`.

- **Pesquisa (XDG Base Directory Specification):** o local designado para
  "arquivos de estado que precisam ser preservados entre diferentes invocações
  do aplicativo" (exemplos da spec: histórico do aplicativo, arquivos usados
  recentemente, estados salvos) é `$XDG_STATE_HOME` (fallback
  `~/.local/state`). `XDG_CONFIG_HOME` é para preferências estáticas e
  `XDG_RUNTIME_DIR` é por sessão de login (pode ser limpo entre logins) —
  nenhum dos dois serve. As especificações XDG Desktop Entry/Portal não
  definem armazenamento de estado de UI. O site oficial
  (specifications.freedesktop.org) estava inacessível a partir do sandbox; o
  texto da Base Directory Specification foi conferido via mirror da ArchWiki.
- **Novo arquivo:** `$XDG_STATE_HOME/ali-glass/state.toml` (fallback
  `~/.local/state/ali-glass/state.toml`), schema `schema_version = 1` +
  `[interface] { last_view_mode, active_theme }`, chaves opcionais.
- **Novo módulo `src/state.rs`:**
  - `UiState::load()` — tolerante: arquivo ausente, ilegível, TOML inválido,
    campos desconhecidos ou `schema_version` estrangeiro retornam `None`
    (estado é não essencial; o lançador inicia a partir da configuração);
  - `UiState::save()` — atômico (arquivo temporário + rename), diretório
    `0700` e arquivo `0600` (mesma política da seção 11.3 da SPEC);
  - `apply_session()` — precedência defaults < tema < `config.toml` <
    `state.toml` (apenas para as chaves de estado); valores inválidos são
    ignorados; o tema do estado é aplicado via `AppConfig::reload_with_theme`
    (mesmo mecanismo do botão de tema);
  - `ViewMode::name()` em `src/ui.rs` dá o nome estável persistido.
- **Ligação (`src/main.rs`, `src/ui.rs`):** o estado é aplicado uma vez na
  inicialização (antes da seleção de backend, portanto vale para layer-shell e
  para o fallback de janela); `State::set_view_mode()` e o botão de tema
  (`toggle_theme`) gravam o estado. Gravação ocorre **apenas** em eventos
  dirigidos pelo usuário — nunca por quadro nem durante animação (SPEC 13.2).
  Falha de gravação é diagnosticada no stderr, nunca fatal.
- **O que NÃO é persistido:** o texto da pesquisa é efêmero por sessão. A
  organização da biblioteca (futuro `library.toml`) permanece separada
  (SPEC 10.1).
- **Efeito colateral aprovado:** o botão de tema do modo Configurações passa a
  persistir a escolha — a SPEC 3.10 registrava o contrário; a 3.21 corrige. O
  valor `theme` do `config.toml` permanece como default quando não há estado.
- **Docs:** SPEC 3.20 → 3.21 — nova seção 11.7, atualização de 11.5
  (`default_view`), 11.6 (persistência do botão de tema), 12 (árvore +
  responsabilidades: `state.rs`), 17 (item 10 resolvido/APROVADO), histórico e
  resumo normativo. Comentário no cabeçalho de `config/default.toml` aponta
  para o estado da sessão.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **54/54** passando (49 anteriores + 5 novos em
  `src/state.rs`: roundtrip save/load, estado ausente/inválido/estrangeiro
  ignorado, estado parcial, permissões 0700/0600, política `apply_session`
  com valores válidos e inválidos).
- `cargo build --release`: OK — binário `target/release/ali-glass`
  recompilado.
- Testes de `state.rs` são herméticos (diretórios temporários; não tocam o
  `$HOME` real).
- Confirmação visual/runtime no Hyprland do usuário pendente (sem display no
  sandbox; `ydotool` não usado, conforme orientação do usuário). O arquivo
  `state.toml` só será criado na primeira troca de layout ou de tema.