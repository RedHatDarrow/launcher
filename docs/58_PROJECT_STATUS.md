# Status 58 — Política de conteúdo das camadas: exemplos comentados (usuário) e diff-only (atual)

**Data:** 2027-01-02 · **Baseline:** SPEC 3.37 · **Escopo:** código (`src/layers.rs`, `src/config.rs`) + SPEC + docs

## O que mudou

A pedido do usuário, a pilha de três camadas (Status 57 / SPEC 3.36) manteve a
estrutura — cada camada com `config.toml`, `theme_day.toml` e `theme_night.toml` —
mas recebeu uma **política de conteúdo** nova (SPEC 3.37, seção 11.6):

1. **Default (embutido)** — inalterado: baseline carregado primeiro.
2. **Usuário** (`$XDG_CONFIG_HOME/ali-glass/`) — na primeira execução recebe
   **apenas exemplos comentados** do que é possível modificar: nenhuma chave
   habilitada, pois o programa já resolve toda opção a partir do padrão embutido.
   Os arquivos documentam as chaves reais (incluindo o seletor `theme`) sem
   ativar nada; o usuário descomenta e ajusta o que quiser.
3. **Sessão atual (current)** (`$XDG_STATE_HOME/ali-glass/`) — contém **somente a
   diferença** em relação à camada do usuário (padrão embutido + modificações do
   usuário em `.config`), nunca uma cópia exaustiva (duplicação desnecessária).
   Semeada como stubs vazios; a cada carga e a cada `record_current`, chaves cujos
   valores já coincidem com os resolvidos pela camada do usuário são removidas do
   arquivo.

## Implementação

- `src/layers.rs`: `seed_user_layer` + `commented_example` (cada linha não vazia do
  corpo embutido vira comentário) e `seed_current_layer` (stubs com cabeçalho)
  substituem `ensure_layer`. `write_config_table`/`set_key`/`remove_key` aceitam o
  cabeçalho-comentário da camada e o preservam em toda gravação programática.
- `src/config.rs`: `build()` poda a camada atual após a carga (`prune_equal`,
  recursivo — tabelas que esvaziam são removidas; chaves que o padrão não define
  sobrevivem), o que também **migra arquivos exaustivos** gravados por versões
  anteriores de volta ao mínimo; `record_current` poda antes de gravar;
  `save_setting_to_user` (lápis) grava a chave no config do usuário sob o
  cabeçalho de exemplos, preservando os exemplos comentados ao lado do valor
  gravado.
- Precedência inalterada: default < tema < config usuário < tema usuário < config
  atual < tema atual; `is_setting_modified` (chip âmbar) e o lápis continuam como
  na SPEC 3.36.
- A seção de desempenho da configuração, que estava duplicada como `## 11.6`, foi
  renumerada **11.8** e movida após a 11.7.

## Verificação

- `cargo check` — 0 erros, 0 avisos.
- `cargo test --release` — **77/77** (3 testes novos em `layers.rs` — exemplos
  comentados só, stubs só, roundtrip de chaves — e 1 novo em `config.rs` —
  `prune_equal` mantém só a diferença e cópia exaustiva poda para vazio).
- `cargo build --release` — OK.
- Verificação headless do binário release com `XDG_CONFIG_HOME`/`XDG_STATE_HOME`
  temporários:
  - camada do usuário: os três arquivos existem, **todas as linhas não vazias são
    comentários**, `tomllib` os lê como tabela vazia, exemplos cobrem `theme`/`[ui]`/
    `[sheet]`; permissões 0600/0700.
  - camada atual: stubs vazios na semeadura; diferença real (`ui.icons.icon_size =
    96.0`) sobrevive à carga e é podada exatamente para `{ui.icons.icon_size =
    96.0}`; cópia exaustiva do config resolvido **migra para stub** (cabeçalho
    preservado); camada do usuário intouched após tudo.
- Configuração real do usuário: intocada (a semeadura nunca sobrescreve); na
  próxima execução, um eventual `config.toml` exaustivo da camada atual será
  podado automaticamente para o mínimo.

## Pendente

- Validação visual por screenshot (SPEC 16.5): a mudança é de arquivos de estado,
  não de renderização — o layout Configurações (chip âmbar + lápis) não mudou de
  aspecto nesta versão. Captura de confirmação cabe ao usuário (ydotool proibido
  desde 2027-01-01; `scripts/capture_states.py` ou inspeção manual).