# Status 56 — Estados dos screenshots codificados em arquivo de dados (TOML)

**Data:** 2027-01-01 · **Baseline:** SPEC 3.35 · **Escopo:** tooling only (sem alteração em `src/`)

## O que mudou

Os 20 estados capturáveis (`scripts/capture_states.py`) saíram do código e passaram
a viver no arquivo de dados **`scripts/capture_states.toml`**. Adicionar um novo
estado para captura/screenshot agora é criar um bloco `[states."nn_nome"]` no TOML —
sem tocar em Python.

### Formato escolhido: TOML (não JSONC)

- Comentários nativos, como o JSONC pedia;
- Parsing pela **stdlib** do Python (`tomllib`) — JSONC exigiria parser fora do padrão;
- Mesmo formato que o projeto já usa em todo lugar (`config/*.toml`, `state.toml`);
- O próprio script já importava `tomllib` (para ler o config do sandbox).

### Schema do arquivo de dados

- `[values]` — literais compartilhados entre estados (`long_text`, `no_match`,
  `filter`), referenciados nos estados como `"$nome"`;
- `[states."nn_nome"]` — um bloco por screenshot; o nome do bloco é o nome do
  arquivo em `.screenshots/<nn_nome>.png`; **a ordem dos blocos é a ordem de
  execução** da bateria;
- Campos por estado: `view` (`icons|cards|list|""` — `""` = Settings, aberto pelo
  clique na engrenagem, nunca grava `last_view_mode`, SPEC 3.22), `theme`
  (`day|night`, obrigatório), `grid` (`scroll|pages`, obrigatório), `type`,
  `hover_tile`, `dots_hover`, `dot`, `tooltip`, `override`
  (lista de `[seção, chave, valor]` para o `config.toml` do sandbox);
- Validação falha cedo e com mensagem explícita: campo desconhecido, enum
  inválido, `override` malformado e referência `$` inexistente são erro
  (exit 2), nunca um estado silenciosamente diferente do pretendido;
- CLI: `--list`, `--dry-run`, `--only`, `--probe` inalterados; novo
  `--states-file` para apontar outro arquivo de dados.

## Verificação (SPEC 16.5 — mudança de tooling; render do app inalterado)

- `--list` e `--dry-run` pós-refactor **idênticos byte a byte** aos gerados pelo
  dicionário `STATES` embutido antes da mudança (diff vazio) — comportamento
  preservado exatamente;
- `python3 -m py_compile` OK;
- Caminhos de erro testados: TOML inválido (linha/coluna), campo desconhecido,
  `theme` inválido, `override` malformado, `$ref` pendente e arquivo ausente —
  todos exit 2 com mensagem clara;
- `scripts/__pycache__` removido (lixo).

**Exceção à verificação visual (SPEC 16.5):** nenhuma superfície do app foi
tocado — a validação equivalencial (saída idêntica) substitui o screenshot.
Capturas reais continuam manuais (`python3 scripts/capture_states.py`; ydotool
proibido desde 2027-01-01 — SPEC 16.5 e memória do projeto).