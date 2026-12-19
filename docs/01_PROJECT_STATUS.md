# Ali Glass — Status do Projeto 01

> **Tipo de documento:** snapshot numerado do estado de implementação  
> **Arquivo:** `DOC/01_PROJECT_STATUS.md`  
> **Data do snapshot:** 19/12/2026  
> **Projeto / crate:** `ali-glass`  
> **Versão declarada no Cargo.toml:** `0.1.0`  
> **Etapa geral:** Fase 1 — estrutura visual, composição do launcher e integração da configuração TOML  
> **Estado de validação:** `cargo check` da integração TOML ainda precisa ser repetido após o último patch de correção de eventos.

---

## 0. Como usar este documento

Este arquivo descreve **o estado conhecido da implementação**, e não os requisitos do produto. Os requisitos normativos estão em `DOC/ALI_GLASS_SPEC.md`.

Uma IA que assumir o projeto deve ler os dois documentos:

1. `ALI_GLASS_SPEC.md`: descreve o que o produto deve ser.
2. O `NN_PROJECT_STATUS.md` com maior prefixo numérico: descreve o que foi implementado, o que falta e quais verificações foram realmente executadas.

### 0.1 Legenda de estado

- **IMPLEMENTADO NO CÓDIGO:** há implementação identificável nos arquivos-fonte entregues/inspecionados; não implica validação em runtime.
- **PARCIAL:** existe uma parte funcional ou uma amostra, mas não o recurso completo definido na SPEC.
- **NÃO INICIADO:** não há implementação identificada nesta etapa.
- **PENDENTE DE VALIDAÇÃO:** o código existe, mas falta confirmar compilação, testes ou comportamento real no CachyOS/Hyprland.
- **VALIDADO:** existe resultado de teste/execução efetivamente reportado ou executado e documentado.

### 0.2 Proveniência e limite deste snapshot

Este status foi elaborado a partir de:

- especificação `ALI_GLASS_SPEC.md`;
- conteúdo dos patches entregues para a base inicial, configuração TOML e correção do callback de eventos;
- saídas de terminal fornecidas pelo usuário nesta conversa.

A pasta de trabalho do usuário (`/home/pessoal/github/dev/launcher`) não foi acessada diretamente por esta sessão. Portanto, a IA seguinte DEVE comparar este documento com o repositório real antes de editar código. Os patches entregues representam o conjunto esperado de alterações, mas não provam por si só que todos foram aplicados ao working tree do usuário.

**Importante sobre a geometria:** a implementação de geometria integrada ao TOML, presente no patch `ali-glass-config-integration-patch.zip`, substitui a versão anterior isolada do arquivo `geometry.rs`. Não reaplicar por cima dela o patch antigo de deslocamento de 25%, pois ele foi criado antes da integração de `LayoutConfig` e `AnimationConfig`. O valor de 25% já está parametrizado no TOML e utilizado pela geometria integrada.

---

# 1. Resumo executivo

O Ali Glass já possui uma **base visual executável em construção**: crate Rust independente, integração pretendida com Wayland Layer Shell, fallback para janela fullscreen, fundo translúcido, folha central com forma superellipse aproximada, animações de entrada baseadas em tempo, três apresentações demonstrativas e carregamento de parâmetros de um arquivo TOML.

Ainda **não é uma biblioteca real de aplicativos**. Os itens apresentados na interface são dados fictícios embutidos em `ui.rs`. Não há descoberta de arquivos `.desktop`, resolução de ícones reais, inicialização dos aplicativos, pastas/grupos editáveis, drag-and-drop de organização ou persistência da biblioteca.

A integração de configuração foi entregue, mas o último `cargo check` reportado pelo usuário encontrou um erro de tipo em `event::listen_with`. Foi entregue um patch corretivo em `src/main.rs`; **a compilação após esse último patch ainda não foi confirmada**.

## 1.1 Etapa atual

**Etapa atual: estabilizar e validar a Fase 1 após a integração do TOML.**

Não iniciar a descoberta real de aplicativos nem a implementação de pastas antes de:

1. confirmar que o patch mais recente de `src/main.rs` foi aplicado;
2. obter `cargo check` sem erros;
3. executar `cargo test` e corrigir falhas;
4. executar o programa no CachyOS/Hyprland e validar o comportamento de layer-shell, fallback, monitor, fundo, folha e animação.

---

# 2. Estado dos requisitos da SPEC

| Área / seção da SPEC | Estado | Situação conhecida |
|---|---|---|
| Rust e crate independente (§2–3) | **IMPLEMENTADO NO CÓDIGO** | Projeto novo `ali-glass`, Rust 2024; não depende da arquitetura legada do Ali. |
| Iced + wgpu (§3) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `iced 0.14.0` com feature `wgpu`; renderer GPU é o caminho configurado. |
| Wayland Layer Shell (§2, §15.1) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `iced_layershell 0.19.1`; camada configurável, padrão `overlay`. |
| Seleção da saída ativa (§5.1) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `StartMode::Active` quando `layer_shell.output = "active"`. |
| Fallback para janela (§2, §15.1) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `backend.mode = "auto"` tenta layer-shell e, se falhar e o fallback estiver habilitado, tenta janela normal fullscreen. |
| Fundo fullscreen translúcido (§4.2) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Canvas desenha o backdrop na superfície; padrão `#090A0D` com opacidade `0.46`. |
| Folha central (§4.3) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Canvas desenha superfície, borda, sombra e brilho; widgets são sobrepostos dentro da área da folha. |
| Superellipse (§4.4) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Quatro arcos amostrados; aproximação matemática própria, não algoritmo proprietário exato da Apple. |
| Geometria 80% + máximo UHD (§5.2) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Configuração padrão `3072 × 1728` logical px, proporção preservada quando habilitado. |
| Padding interno de 10% (§5.4) | **IMPLEMENTADO NO CÓDIGO** | Quatro bordas independentes no TOML, cada uma padrão `0.10`. |
| Animação de abertura (§6) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Fundo, atraso da folha, crescimento, deslocamento e easing são dirigidos por tempo e configuração. |
| Três modos de apresentação (§7) | **PARCIAL** | Ícones, cartões e lista existem, mas usam conteúdo fictício e glifos, não aplicativos/ícones reais. |
| Pesquisa (§7.6) | **PARCIAL** | Campo funcional para filtrar os dados demonstrativos por nome e categoria; não é ainda pesquisa global/fuzzy do catálogo real. |
| Descoberta `.desktop` (§8.1) | **NÃO INICIADO** | Não implementada. |
| Metadados e ícones reais (§8.2–8.3) | **NÃO INICIADO** | Ainda não existe integração de leitura/tema de ícones Freedesktop. Features `image` e `svg` estão habilitadas como preparação, mas não há carregamento de ícones reais. |
| Iniciar aplicativos (§8.4) | **NÃO INICIADO** | Ainda não há ação de lançamento de aplicativos. |
| Pastas/grupos (§9) | **NÃO INICIADO** | Não há criação, abertura, renomeação, movimentação ou ordenação de pastas. |
| Persistência da biblioteca (§10) | **NÃO INICIADO** | A persistência atual cobre apenas configuração; organização e layout de apps ainda não existem. |
| Configuração TOML (§11) | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Leitura, defaults embutidos, merge de chaves ausentes, validação, caminho XDG e criação inicial. |
| Sem I/O por frame (§11.6, §13) | **IMPLEMENTADO NO CÓDIGO** | Configuração é carregada durante a inicialização e mantida em `Launcher.config`. |
| Benchmarks/perfil real (§13) | **NÃO VALIDADO** | Não há medições de FPS, CPU, GPU, memória ou latência de abertura. |
| Segurança da biblioteca de apps (§14) | **AINDA NÃO APLICÁVEL / PENDENTE** | O scanner e o lançador de `.desktop` ainda não existem; a revisão de segurança específica dessa futura funcionalidade ainda deve ser feita. |

---

# 3. Arquitetura e dependências no código

## 3.1 Dependências declaradas

O `Cargo.toml` do patch integrado declara:

| Dependência | Versão declarada | Função |
|---|---:|---|
| `iced` | `0.14.0` | Framework GUI e widgets. |
| `iced_layershell` | `0.19.1` | Integração Wayland Layer Shell. |
| `serde` | `1.0` | Derivação de desserialização para configuração tipada. |
| `toml` | `0.8` | Parser/serializer TOML. |

Features habilitadas no Iced:

- `wgpu`
- `wayland`
- `canvas`
- `image`
- `svg`
- `crisp`
- `thread-pool`

O executor `thread-pool` foi adicionado depois do erro de compilação que informava que nenhum executor de futures havia sido habilitado. Não remover essa feature sem escolher e testar explicitamente outro executor (`tokio` ou `smol`, por exemplo).

O perfil `release` declara `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = "symbols"` e `panic = "abort"`.

## 3.2 Estrutura de arquivos conhecida

A estrutura do conjunto de patches da Fase 1 é:

```text
ali-glass/
├── Cargo.toml
├── README.md
├── CHANGELOG-phase1.1.md
├── config/
│   └── default.toml
├── docs/
│   └── design-decisions.md
└── src/
    ├── main.rs
    ├── config.rs
    ├── animation.rs
    ├── geometry.rs
    ├── scene.rs
    └── ui.rs
```

`config/default.toml` é o template embutido no binário por `include_str!`; ele não é o arquivo de preferências pessoal do usuário. O arquivo pessoal é criado em `~/.config/ali-glass/config.toml`, respeitando `XDG_CONFIG_HOME` quando válido.

A pasta documental do repositório deve ficar separada do diretório técnico `docs/`:

```text
DOC/
├── ALI_GLASS_SPEC.md
└── 01_PROJECT_STATUS.md
```

## 3.3 Responsabilidades atuais dos módulos

| Módulo | Responsabilidade implementada |
|---|---|
| `main.rs` | Carrega a configuração, escolhe backend, cria a aplicação Iced/Layer Shell, trata eventos, mensagens, fechamento e fallback. |
| `config.rs` | Estruturas Serde, defaults, caminho XDG, criação do arquivo, merge, parsing, validações e parser de cor hexadecimal. |
| `animation.rs` | Relógio baseado em `Instant`, progressos do backdrop/folha e curvas de easing. |
| `geometry.rs` | Cálculo responsivo da folha, escala animada e deslocamento vertical de assentamento. |
| `scene.rs` | Canvas do Iced para backdrop, forma da folha, contorno, sombras, brilho e superellipse aproximada. |
| `ui.rs` | Dados demonstrativos, pesquisa por nome/categoria, alternância e layouts de ícones/cartões/lista. |

Os módulos `apps/`, `library/` e `search/` previstos na SPEC ainda não existem no conjunto de arquivos entregue.

---

# 4. Backend e comportamento da superfície

## 4.1 Layer Shell

O caminho Layer Shell usa `iced_layershell::application` e `LayerShellSettings`.

Configuração padrão prevista no `config/default.toml`:

| Parâmetro | Valor |
|---|---|
| `backend.mode` | `"auto"` |
| `launcher.namespace` | `"ali-launcher"` |
| `layer_shell.layer` | `"overlay"` |
| `layer_shell.output` | `"active"` |
| `layer_shell.keyboard_interactivity` | `"exclusive"` |
| `layer_shell.exclusive_zone` | `-1` |
| `layer_shell.anchors` | `top`, `bottom`, `left`, `right` |
| `layer_shell.events_transparent` | `false` |

O programa mapeia `background`, `bottom`, `top` e `overlay` para os valores de `Layer`; `active`, `all` e um nome de saída são mapeados para `StartMode`.

**Ainda não há confirmação de execução real no compositor.** A compilação, a seleção correta do monitor ativo, o foco exclusivo e a permanência na camada Overlay precisam ser testados no Hyprland.

## 4.2 Fallback

`backend.mode` aceita:

- `auto`: tenta Layer Shell; se a inicialização retornar erro e `window_fallback.enabled = true`, abre janela normal;
- `layer_shell`: exige Layer Shell e retorna o erro se a inicialização falhar;
- `window`: força o caminho de janela.

O argumento `--windowed` também força o caminho de janela. A janela utiliza as opções declaradas em `[window_fallback]`; o template a define como fullscreen, sem decoração, transparente e não redimensionável.

O fallback é implementado no código, mas ainda falta testar que a janela realmente fique fullscreen e com transparência adequada no ambiente do usuário.

## 4.3 Composição visual: uma superfície, duas camadas visuais

O projeto não cria duas superfícies Wayland independentes. Ele cria uma superfície fullscreen do Layer Shell e compõe dentro dela:

1. backdrop fullscreen;
2. folha visual com sombra, borda e brilho;
3. widgets da interface posicionados dentro da folha.

Backdrop e forma da folha são desenhados com o Canvas do Iced (`scene.rs`); a interface é sobreposta como widgets (`ui.rs`). Essa composição evita sincronizar duas janelas/superfícies separadas e corresponde às duas camadas visuais pretendidas pelo usuário.

---

# 5. Geometria e aparência atualmente implementadas

Os valores abaixo são os valores padrão do template `config/default.toml`, não valores imutáveis.

## 5.1 Geometria

| Parâmetro | Valor padrão |
|---|---:|
| Ocupação da saída | `0.80` |
| Preservar proporção da saída | `true` |
| Largura máxima | `3072 logical px` |
| Altura máxima | `1728 logical px` |
| Unidade | `logical_pixels` |
| Padding em cada borda | `0.10` |

A implementação integrada de `geometry.rs` calcula um fator uniforme quando `preserve_screen_aspect_ratio = true`, aplicando o menor valor entre a fração de tela, limite de largura, limite de altura e `1.0`. A escala é aplicada uniformemente para preservar a proporção.

O arquivo integrado possui testes declarados para:

- manter proporção em 16:9;
- iniciar em 85%, terminar centralizado e validar o deslocamento de 25%;
- respeitar o teto 3072 × 1728 em saída ultrawide.

Esses testes estão escritos, mas a execução de `cargo test` não foi reportada.

## 5.2 Fundo

| Parâmetro | Valor padrão |
|---|---|
| Cobre toda a saída | `true` |
| Cor | `#090A0D` |
| Opacidade | `0.46` |

O Canvas desenha um retângulo da dimensão total da superfície. A opacidade é multiplicada pelo progresso da animação do backdrop.

Não há blur real do wallpaper nesta etapa. A transparência deixa a composição do desktop aparecer, mas não produz o desfoque de fundo nativo do macOS.

## 5.3 Folha

| Parâmetro | Valor padrão |
|---|---|
| Cor | `#1B1E25` |
| Opacidade | `0.94` |
| Formato | `superellipse` |
| Expoente | `4.4` |
| Segmentos por canto | `24` |
| Razão do raio | `0.035` |
| Raio mínimo | `24 logical px` |
| Raio máximo | `42 logical px` |
| Borda | `#EDF2FF`, opacidade `0.15`, largura `1.2` |

A superellipse é aproximada por quatro arcos amostrados e uma potência `2 / exponent`. A implementação não reproduz o algoritmo proprietário da Apple.

## 5.4 Sombra e brilho

O template define:

- sombra habilitada;
- seis camadas;
- cor preta;
- opacidade `0.014` por camada;
- expansão incremental a partir de `2.0`;
- deslocamento vertical inicial de `8.0` e incremento de `1.5`;
- brilho superior habilitado, branco, opacidade `0.10`, largura `1.0`;
- brilho entre `12%` e `88%` da largura da folha.

O Canvas desenha essas camadas durante a renderização. A qualidade e o custo reais precisam ser medidos em runtime.

---

# 6. Animação atual

`AnimationClock` usa `Instant` e recebe atualizações através da subscription `window::frames()`. O progresso é calculado a partir do tempo decorrido, não de um contador de frames.

Valores padrão:

| Parâmetro | Valor |
|---|---:|
| Easing | `ease_out_cubic` |
| Fade do fundo | `260 ms` |
| Atraso da folha | `200 ms` |
| Crescimento da folha | `460 ms` |
| Escala inicial | `0.85` |
| Início da centralização | `0.95` |
| Deslocamento vertical inicial | `25.0%` da altura final |
| Conteúdo acompanha opacidade da folha | `true` |

### 6.1 Sequência efetiva projetada pelo código

1. O relógio da animação começa quando `Launcher` é criado.
2. O fundo progride de opacidade zero até o valor configurado ao longo de `backdrop_fade_ms`.
3. A folha espera `sheet_delay_ms` antes de iniciar seu crescimento.
4. A folha cresce de `sheet_initial_scale` para `1.0` durante `sheet_growth_ms`.
5. O centro começa `sheet_initial_vertical_offset_percent` abaixo do centro da saída, em relação à altura final da folha.
6. O deslocamento é mantido até a escala alcançar `sheet_settle_start_scale`; depois diminui até zero durante o restante do crescimento.
7. O conteúdo utiliza o progresso da folha para sincronizar a opacidade quando `content_follows_sheet_opacity = true`.

O template atual resulta em 85% → 100%, com deslocamento de 25%, início do assentamento em 95% e tempo total de folha de aproximadamente 660 ms incluindo o atraso.

`AnimationClock::is_running()` encerra a subscription de frames depois do término do fade/crescimento, com margem de 40 ms.

### 6.2 Curvas suportadas

O código reconhece `linear`, `ease_out_cubic`, `ease_out_quart` e `ease_in_out_cubic`. A curva padrão é `ease_out_cubic`.

### 6.3 O que falta

- animação de fechamento;
- teste de sincronização de fade e crescimento em monitores com diferentes refresh rates;
- confirmação visual no monitor real;
- medição de frame pacing, CPU e GPU.

---

# 7. Interface demonstrativa

`ui.rs` implementa `ViewMode::{Icons, Cards, List}` e apresenta um seletor entre os três modos.

## 7.1 Dados

A constante `DEMO_APPS` contém doze itens fictícios, com nome, categoria, glifo, cor RGB e descrição. Exemplos incluem Browser, Files, Terminal, Editor, Music, Photos, Calendar, Settings, Notes, Messages, Video e Archive.

Os glifos (letras/símbolos) e as cores são placeholders. Não são ícones provenientes dos aplicativos instalados.

## 7.2 Modo Ícones

- grade com número de colunas configurável;
- tamanho do ícone, largura do tile, espaçamentos, raio, borda e tamanho de rótulo configuráveis;
- ícone atualmente é um container colorido com um glifo de texto.

## 7.3 Modo Cartões

- grade com colunas configuráveis;
- largura, padding, dimensões do ícone, tipografia, espaços, superfície, borda e raio configuráveis;
- apresenta título, descrição e categoria dos dados demonstrativos.

## 7.4 Modo Lista

- linhas com ícone-placeholder, título e categoria;
- espaçamento, padding, tipografia, superfície, borda, raio e glifo de disclosure configuráveis.

## 7.5 Pesquisa

O campo de busca atual filtra a lista demonstrativa por substring em `name` ou `category`, após `trim()` e conversão para minúsculas. Não existe indexação, pesquisa fuzzy, busca por keywords/metadados Freedesktop ou pesquisa de aplicativos reais.

## 7.6 Conteúdo ainda não implementado

- ícones reais e temas de ícones;
- aplicações instaladas;
- pastas/grupos;
- categorias dinâmicas;
- favoritos, recentes ou ranking por uso;
- drag-and-drop;
- scroll/paginação de um catálogo real;
- abrir/iniciar aplicativos.

---

# 8. Configuração TOML

## 8.1 Arquivo e carregamento

O template embutido está em `config/default.toml` e é incluído no binário através de `include_str!` em `config.rs`.

O arquivo do usuário é:

```text
$XDG_CONFIG_HOME/ali-glass/config.toml
```

Se `XDG_CONFIG_HOME` não estiver definido como caminho absoluto, o caminho de fallback é:

```text
~/.config/ali-glass/config.toml
```

O caminho é construído no módulo `config.rs`.

## 8.2 Primeira execução e proteção

A implementação:

- cria o diretório de configuração, se necessário;
- em Unix, define o diretório com modo `0700`;
- cria o arquivo usando `create_new`, para não substituir um arquivo preexistente;
- em Unix, solicita modo `0600` para o arquivo novo;
- grava o template padrão apenas na primeira criação;
- lê o arquivo e mescla suas chaves com os defaults embutidos em memória;
- não reescreve o arquivo do usuário apenas porque há chaves ausentes.

Se o carregamento/validação falhar, `main.rs` emite uma mensagem para stderr e inicializa com `AppConfig::defaults()`, sem sobrescrever intencionalmente o arquivo de configuração.

## 8.3 Desserialização e validação

As estruturas derivam `Deserialize` de Serde e utilizam `deny_unknown_fields`. O código valida, entre outros itens:

- versão de schema (`schema_version = 1`);
- valores enumerados de backend, layer, teclado, anchors e easing;
- dimensões, frações e padding;
- durações e escalas de animação;
- opacidades;
- expoente, segmentos e raios da superellipse;
- parâmetros de sombra e highlight;
- diversos valores de tipografia, espaçamento e estilo dos modos.

As cores são analisadas por helper `config::color()`.

## 8.4 Escopo real de configuração

O template possui seções para launcher, backend, layer-shell, janela fallback, rendering, layout, animation, background, sheet, shadow, top highlight, cores de texto e UI (incluindo search, mode switch, icons, cards e list).

A configuração é carregada uma vez no início e mantida em `Launcher.config`. Não há observador de arquivo nem hot reload. Depois de editar o TOML, é necessário reiniciar o programa.

## 8.5 Testes de configuração presentes no código

Há testes declarados para:

- desserializar e validar defaults embutidos;
- confirmar o teto 3072 × 1728;
- confirmar merge de configuração parcial com defaults;
- interpretar cor hexadecimal RGB.

Ainda não há confirmação de que `cargo test` foi executado após a integração.

---

# 9. Testes e verificação

## 9.1 Histórico de compilação reportado

| Ordem | Código em teste | Resultado reportado |
|---|---|---|
| 1 | Base inicial, antes da configuração TOML | `cargo check` falhou porque nenhum executor de futures do Iced estava habilitado. |
| 2 | Depois de adicionar a feature `thread-pool` e corrigir erros de tipos/lifetimes/macro em três arquivos | `cargo check` terminou com sucesso, mas essa validação foi anterior à integração TOML. |
| 3 | Depois da integração TOML | `cargo check` falhou em `src/main.rs` porque `event::listen_with` recebeu uma closure que capturava `close_on_escape`, mas a API exigia ponteiro de função. |
| 4 | Depois da falha de integração | Foi entregue `ali-glass-event-fix.zip`, contendo somente `src/main.rs`, com `event::listen_with(map_event)` e tratamento da configuração em `update()`. Ainda não foi recebido novo resultado de compilação. |

### Estado de verificação atual

- `cargo check` da versão exatamente correspondente ao último patch: **PENDENTE**.
- `cargo test`: **NÃO REPORTADO**.
- `cargo run --release`: **NÃO REPORTADO**.
- Teste real no Hyprland/CachyOS: **NÃO REPORTADO**.
- Benchmarks de desempenho: **NÃO REALIZADOS / NÃO REPORTADOS**.

Não afirmar que a versão atual compila até receber um novo resultado do usuário ou executar os comandos no repositório real.

## 9.2 Erros anteriores resolvidos por patches

- Falta de executor Iced: resolvida no `Cargo.toml` com `thread-pool`.
- Inferência de tipo do widget de estado vazio e lifetimes nos modos de UI: foram corrigidos nos patches de compilação.
- Closure de tema sem tipo explícito e variantes da macro de Layer Shell: correções incluídas em patches anteriores.
- Callback de evento capturando `close_on_escape`: patch separado entregue; validação posterior ainda pendente.

Um aviso antigo sobre campos `final_width`/`final_height` não utilizados veio de uma versão anterior de `geometry.rs`. A geometria integrada ao TOML não declara esses campos; não tratar esse warning antigo como aviso confirmado da versão atual.

---

# 10. Segurança e confiabilidade atuais

O escopo atual é um protótipo visual sem descoberta ou execução de aplicativos reais.

Medidas identificadas no código de configuração:

- diretório de configuração privado (`0700` em Unix);
- arquivo novo com permissões `0600` em Unix;
- criação exclusiva para evitar sobrescrita de arquivo existente;
- validação de valores e esquema;
- configuração inválida não é automaticamente substituída por defaults no disco.

Ainda não foi feita uma auditoria completa de dependências da nova base Ali Glass. Antes de adicionar descoberta e inicialização de `.desktop`, devem ser definidos e revisados os caminhos de confiança, resolução de ícones, tratamento de metadados e mecanismo seguro de lançamento sem shell concatenado.

---

# 11. Pendências prioritárias

## P0 — Estabilização imediata

1. Confirmar que `src/main.rs` do `ali-glass-event-fix.zip` está aplicado.
2. Executar `cargo check` no repositório real.
3. Corrigir qualquer novo erro de compilação sem substituir arquivos desnecessariamente.
4. Executar `cargo test` e corrigir falhas nos testes de geometria, animação e configuração.
5. Executar `cargo run --release` no CachyOS/Hyprland.

## P1 — Validação visual e de interação

1. Confirmar se a superfície abre em `Layer::Overlay`.
2. Confirmar se a saída ativa/focada é utilizada.
3. Confirmar captura exclusiva do teclado e fechamento com Escape.
4. Confirmar clique fora/fechamento pelo backdrop.
5. Confirmar fundo fullscreen e transparência.
6. Confirmar tamanho, proporção, limite 3072 × 1728 e padding.
7. Avaliar visualmente a superellipse, borda, sombra e highlight.
8. Avaliar a sequência de animação: backdrop fade, atraso de 200 ms, escala 85% → 100%, offset 25% até 95%, assentamento final.
9. Testar o fallback normal com `backend.mode = "auto"` e com `--windowed`.
10. Testar em tela 4K/HiDPI e em ultrawide, quando possível.

## P2 — Biblioteca real de aplicativos

Somente após a Fase 1 estar estável:

1. Criar modelo de aplicativo.
2. Descobrir arquivos `.desktop` nos diretórios XDG relevantes.
3. Respeitar `Hidden`, `NoDisplay`, `OnlyShowIn`, `NotShowIn`, `TryExec` e campos Freedesktop necessários.
4. Resolver nomes localizados, categorias, keywords e ícones via tema de ícones.
5. Implementar lançamento com APIs GIO apropriadas, sem concatenar `Exec` em shell.
6. Ligar os três modos aos dados reais.
7. Criar busca adequada aos metadados.

## P3 — Pastas/grupos e persistência

1. Modelar pastas e aplicativos.
2. Definir operações de criar/renomear/abrir/fechar.
3. Implementar mover itens entre raiz e pastas.
4. Implementar drag-and-drop.
5. Definir comportamento para aplicativos removidos/duplicados.
6. Persistir layout independentemente de `config.toml`.

---

# 12. Próximas informações que devem ser obtidas do usuário

A próxima IA deve pedir/receber resultados concretos destes comandos, sem presumir sucesso:

```bash
cargo check
cargo test
cargo run --release
```

Para verificar o compositor e a sessão, se houver problemas de layer-shell:

```bash
printf 'WAYLAND_DISPLAY=%s\n' "$WAYLAND_DISPLAY"
printf 'XDG_SESSION_TYPE=%s\n' "$XDG_SESSION_TYPE"
hyprctl monitors -j
```

O resultado do lançamento deve descrever: se o app apareceu, em qual monitor, se ocupou a tela toda, se o teclado foi capturado, se Escape e clique fora funcionaram e como a animação foi percebida.

---

# 13. Regra para próximos snapshots

Este é o primeiro relatório numerado: `01_PROJECT_STATUS.md`.

Quando houver uma atualização relevante de estado (por exemplo, Fase 1 validada, biblioteca `.desktop` concluída, pastas implementadas), criar um novo arquivo na pasta `DOC/` com o próximo prefixo numérico livre:

```text
DOC/
├── ALI_GLASS_SPEC.md
├── 01_PROJECT_STATUS.md
├── 02_PROJECT_STATUS.md       # próximo snapshot quando houver progresso relevante
└── 03_PROJECT_STATUS.md       # snapshot posterior
```

Regras:

- não sobrescrever snapshots anteriores;
- incrementar o prefixo com dois dígitos no mínimo (`01`, `02`, `03`...);
- o status de maior número é o snapshot atual;
- cada snapshot deve conter data, resumo da etapa, estado dos requisitos, testes executados e próximos passos;
- a SPEC permanece com nome estável e só muda quando requisitos ou decisões aprovadas mudarem.

---

## Resumo do estado atual

O Ali Glass está na **Fase 1, em estabilização após a integração do `config.toml`**. A arquitetura-base em Rust/Iced/wgpu/Layer Shell, composição de fundo e folha, geometria responsiva, animação de abertura, três visualizações demonstrativas e configuração TOML estão implementadas nos arquivos-fonte entregues. O código ainda não foi validado em execução real pelo usuário. O último `cargo check` da versão com TOML reportou um erro de callback; foi entregue uma correção em `src/main.rs`, mas falta novo `cargo check` e `cargo test`. A biblioteca real de aplicativos, ícones reais, lançamento, pastas/grupos e persistência de organização ainda não começaram.
