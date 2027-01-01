# Status 59 — Pente-fino de configuração e limpeza do layout Configurações

> Snapshot de progresso (ver `docs/WHAT.md` para a metodologia). A especificação
> normativa é `docs/ALI_GLASS_SPEC.md` (versão **3.38**). Este arquivo registra
> apenas o estado e a evidência; o "que deve ser" mora na SPEC.

## Pedido do usuário

> "refaça as configurações. elimine o que ficou obsoleto. adicione o que foi
> inserido novo. confira a config atual padrão, a do usuário e a do estado atual
> e migre para o novo formato. no layer 'settings' atual várias configs não
> existem. outras que existem, se modificadas não persistem e não aparece o
> ícone de gravação na config do usuário. faça um pente fino por discrepâncias
> em relação ao estado atual do projeto."

## O que foi feito

### 1. Pente-fino das três camadas de configuração

| Camada | Arquivo | Estado |
| --- | --- | --- |
| Default (embutido) | `config/default.toml` + `config/theme_day.toml` + `config/theme_night.toml` | Limpo: chaves aposentadas `ui.subtitle` e `ui.section_spacing` removidas. Todas as chaves novas das SPEC 3.x presentes (`theme`, `ui.icons.grid_mode`, `max_grid_width`, `rows`, `ui.settings.columns`, `column_spacing`, `min_card_width_inches`, `min_card_width_fallback_fraction`, …). |
| Usuário | `$XDG_CONFIG_HOME/ali-glass/` (`config.toml` + temas) | Migrado: `ui.subtitle` e `ui.section_spacing` removidos (backup `config.toml.bak.20270101-144824`). Demais chaves aposentadas já ausentes. `theme = "night"` + 45 customizações preservadas 1:1. |
| Sessão atual | `$XDG_STATE_HOME/ali-glass/` (`config.toml` + temas) | Migrado: `theme_day.toml`/`theme_night.toml` redefinidos para stubs de diferença (os arquivos-copya completos leftovers de 30/12 foram para `*.bak.20270101-144824`); `config.toml` mantém só a diferença real (`theme = "day"`). |

Chaves aposentadas continuam listadas em `RETIRED_KEYS` (`src/config.rs`) e são
descartadas na carga, então um arquivo antigo nunca quebra a inicialização.

### 2. Layout Configurações — entradas que "não existem" removidas

O layout expunha quatro cartões de demonstração que **não correspondiam a
nenhuma chave de configuração real** (ícone, título, descrição e valor fixos, sem
ação): "Accent color", "Start with Hyprland", "Language" e "About". Eles eram a
causa de "várias configs não existem". Foram removidos (`DEMO_SETTINGS` e o tipo
`DemoSetting` eliminados de `src/ui.rs`).

O layout agora expõe **exatamente as seis opções registráveis** definidas na
SPEC 11.6 — tema, estilo de grade de ícones e tamanho de ícone de cada layout
(`icons`/`cards`/`list`/`settings`) — todas interativas, com persistência na
camada da sessão e lápis de gravação.

### 3. Persistência do lápis corrigida

`record_current_in` (`src/config.rs`) agora mantém `self.current_overlay`
sincronizado com o arquivo recém-gravado (`self.current_overlay = pruned`). Antes,
`toggle_grid_mode` e `cycle_icon_size` (que não recarregam a config) deixavam o
overlay em memória desatualizado, então `is_setting_modified` devolvia `false`: o
chip âmbar de modificação e o lápis não apareciam e a opção não parecia alterada
na sessão. Agora a opção modificada é marcada imediatamente.

## Discrepâncias encontradas (pente-fino)

1. **Entradas falsas no layout Configurações** — quatro cartões de demonstração
   sem chave de configuração correspondente. **Corrigida** (removidas).
2. **Lápis/marcador ausentes e mudança sem efeito em sessão** — `record_current`
   não atualizava o overlay em memória. **Corrigida.**
3. **Chaves aposentadas no default e no config do usuário** — `ui.subtitle`,
   `ui.section_spacing`. **Removidas** (e já cobertas por `RETIRED_KEYS`).
4. **Camada da sessão com cópias completas de tema** (formato pré-3.37) — os
   `theme_day.toml`/`theme_night.toml` da camada de estado eram cópias idênticas
   às do usuário. **Redefinidos para stubs** de diferença.
5. **Divergência de tema entre camadas (sinalizada, não alterada):** o config do
   usuário define `theme = "night"`, mas a camada da sessão registra
   `theme = "day"`. Como a camada da sessão tem precedência, o tema efetivo é
   **day**. Isso é comportamento esperado da pilha (a sessão retoma o último tema
   usado), porém difere da preferência persistente do usuário. cabe ao usuário
   alternar de volta para "night" no layout Configurações (agora o lápis aparece)
   ou limpar a chave da camada de sessão. **Nenhuma das duas ações foi tomada
   silenciosamente.**

## Verificação

- `cargo check --offline`: **0 erros, 0 avisos**.
- `cargo test --offline --release`: **78/78 passaram** (inclui
  `record_current_marks_option_modified_in_memory`, `retired_keys_are_stripped_before_deserialization`,
  `prune_equal_keeps_only_the_difference_against_the_user_layer`).
- `cargo build --offline --release`: **OK** (`target/release/ali-glass`, mais
  novo que `src/ui.rs`).
- TOML válido e sem chaves aposentadas nos três arquivos de cada camada
  (verificação `tomllib`).
- Execução headless do binário release com os configs reais do usuário (XDG
  temporário): carregou **sem** cair no default embutido (apenas o esperado "no
  Wayland compositor socket available" do sandbox); a camada de sessão manteve a
  diferença `theme = "day"`.

## Pendente

- **Validação visual por screenshot (SPEC 16.5):** o layout Configurações agora
  mostra só os seis cartões reais; a confirmação visual (cards, chip âmbar e
  lápis ao alterar uma opção) depende do usuário — a IA não toma controle da
  interface (ydotool proibido desde 2027-01-01). Reportado explicitamente como
  **não verificado visualmente**.
- Decisão do usuário sobre a divergência de tema (item 5) e sobre eventual
  exposição de opções adicionais no layout Configurações.