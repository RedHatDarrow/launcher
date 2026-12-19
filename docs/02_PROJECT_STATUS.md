# Ali Glass — Status do Projeto 02

> **Tipo de documento:** snapshot numerado do estado de implementação  
> **Arquivo:** `docs/02_PROJECT_STATUS.md`  
> **Data do snapshot:** 19/12/2026  
> **Projeto / crate:** `ali-glass`  
> **Versão declarada no Cargo.toml:** `0.1.0`  
> **Etapa geral:** Fase 1 — estabilização da base visual, configuração e ativação por instância única  
> **Estado de validação:** o patch de instância única foi preparado, mas ainda precisa ser aplicado ao repositório do usuário e validado com `cargo check`, `cargo test` e teste em runtime.

---

## 0. Como usar este documento

Este arquivo descreve o estado conhecido do projeto após a inclusão da primeira implementação de instância única. Ele não substitui os requisitos normativos.

Uma IA que assumir o projeto DEVE ler:

1. `docs/ALI_GLASS_SPEC.md` — especificação completa do produto e requisitos aprovados.
2. Este arquivo, por ser o maior prefixo numérico — posição atual, implementação, validação e próximas tarefas.

O snapshot `01_PROJECT_STATUS.md` permanece como histórico e não deve ser sobrescrito.

### 0.1 Legenda

- **IMPLEMENTADO NO CÓDIGO:** há implementação nos arquivos-fonte do patch descrito; não implica validação.
- **PARCIAL:** existe apenas parte do comportamento esperado ou dados demonstrativos.
- **PENDENTE DE VALIDAÇÃO:** falta confirmar compilação, testes ou comportamento em execução.
- **NÃO INICIADO:** não há implementação identificada.
- **VALIDADO:** há evidência concreta de teste/execução bem-sucedidos.

### 0.2 Proveniência

Este snapshot foi elaborado a partir dos patches gerados durante o desenvolvimento e dos resultados de terminal fornecidos pelo usuário. A sessão não acessa diretamente o working tree em `/home/pessoal/github/dev/launcher`; antes de integrar, a próxima IA deve conferir `git status`, `git diff` e o conteúdo real dos arquivos.

O conjunto atual pressuposto é a base visual inicial, sobreposta pela integração TOML e pela correção de `event::listen_with`, seguida pelo patch de instância única descrito neste snapshot (incluindo `fs2` em `Cargo.toml`). O último patch não foi compilado nesta sessão.

---

# 1. Resumo executivo

O Ali Glass está na **Fase 1 — estabilização da base visual e dos mecanismos de inicialização**. O código entregue até aqui contém a composição visual do backdrop e da folha, animações temporizadas, geometria responsiva, três modos demonstrativos (ícones, cartões e lista), configuração TOML, integração com Layer Shell e fallback de janela.

A biblioteca real de aplicativos ainda não foi implementada: os itens da interface continuam sendo dados demonstrativos. Descoberta `.desktop`, ícones reais, lançamento de aplicativos, pastas/grupos, drag-and-drop e persistência da biblioteca continuam pendentes.

A modificação mais recente adiciona o comportamento de instância única toggle: a primeira execução deve abrir o launcher; uma execução subsequente deve enviar uma solicitação IPC à instância ativa, que então fecha graciosamente. A coordenação é protegida por um lock exclusivo de kernel via `fs2`, com socket Unix usado somente para transportar o comando.

**A implementação de toggle ainda é um patch não validado.** Não afirmar que a funcionalidade compila ou funciona até o usuário confirmar os testes.

## 1.1 Prioridade imediata

1. Aplicar `src/instance.rs` novo e o patch localizado de `src/main.rs`.
2. Executar `cargo check`.
3. Executar `cargo test`.
4. Testar o ciclo abrir → segunda execução fecha → terceira execução abre novamente.
5. Repetir o teste com backend Layer Shell e, se necessário, com `--windowed`.
6. Inspecionar permissões e limpeza do socket em `$XDG_RUNTIME_DIR/ali-glass.sock`.

Não iniciar a biblioteca real antes de estabilizar e validar esta fase.

---

# 2. Estado em relação à SPEC

| Requisito | Estado | Evidência / observação |
|---|---|---|
| Projeto Rust independente | **IMPLEMENTADO NO CÓDIGO** | Crate `ali-glass`, Rust 2024. |
| Iced + wgpu | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `iced 0.14.0`, feature `wgpu`. |
| Layer Shell Overlay | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `iced_layershell 0.19.1`, camada configurável. |
| Saída ativa | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `StartMode::Active` para `output = "active"`. |
| Fallback de janela | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `backend.mode = "auto"` e fallback habilitado. |
| Backdrop e folha | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Canvas + widgets, transparência e estilo configuráveis. |
| Geometria 80% com limite 3072×1728 | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Valores configurados em logical pixels, proporção preservada. |
| Deslocamento inicial da folha de 25% | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Integrado em `geometry.rs`/TOML; não reaplicar o patch antigo isolado. |
| Animação do fundo e da folha | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Baseada em `Instant` e `window::frames()`. |
| Modos ícones/cartões/lista | **PARCIAL** | UI demonstrativa; sem aplicativos reais. |
| Configuração TOML | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | `config.rs`, `config/default.toml`, Serde e TOML. |
| Configuração lida fora do ciclo de renderização | **IMPLEMENTADO NO CÓDIGO** | Carregada na inicialização e mantida em `Launcher.config`. |
| Instância única toggle | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | `src/instance.rs` usa lock exclusivo `fs2`, socket Unix local e `main.rs` recebe evento Iced. |
| Descoberta `.desktop` | **NÃO INICIADO** | Planejada para etapa posterior. |
| Ícones reais / tema Freedesktop | **NÃO INICIADO** | Ainda não implementados. |
| Lançamento de aplicativos | **NÃO INICIADO** | Ainda não implementado. |
| Pastas/grupos e drag-and-drop | **NÃO INICIADO** | Ainda não implementados. |
| Persistência da biblioteca | **NÃO INICIADO** | TOML atual é apenas configuração do programa. |
| Testes de performance GPU | **NÃO VALIDADO** | Sem métricas fornecidas. |

---

# 3. Detalhes da nova implementação: instância única

## 3.1 Comportamento pretendido

- Primeira execução: adquire o endpoint IPC e inicializa a interface.
- Execução subsequente: conecta ao endpoint, envia `TOGGLE\n` e termina sem abrir outra interface.
- Instância principal: recebe o comando como mensagem Iced (`ToggleRequested`) e sai por `iced::exit()`.
- Depois do encerramento: o endpoint é removido pelo guard; uma execução futura pode adquirir um novo socket.
- O mecanismo é independente do backend escolhido, portanto vale para Layer Shell e fallback de janela.

## 3.2 Transporte

- Lock persistente: `$XDG_RUNTIME_DIR/ali-glass.lock`, permissões `0600`, aberto durante a vida da instância e bloqueado exclusivamente via `fs2::FileExt::try_lock_exclusive`.
- Socket Unix: `$XDG_RUNTIME_DIR/ali-glass.sock`.
- Diretório: exige `XDG_RUNTIME_DIR` definido, diretório privado (sem permissões de grupo/outros) e, quando `HOME` está definido, mesmo UID do diretório pessoal.
- Socket: permissões `0600`.
- O arquivo de lock não é removido no encerramento; o kernel libera o lock quando o descritor fecha. O socket é removido pelo guard.
- Mensagem: `TOGGLE\n`.
- Adiciona a crate `fs2` para coordenação atômica por lock de kernel, evitando uma corrida durante a recuperação de sockets obsoletos.
- Não usa shell, signal externo ou polling por frame.
- A recepção é feita por worker thread e convertida em evento através de `iced::stream::channel` / `Subscription::run`.
- Um caminho de socket preexistente só é recuperado depois que o processo obteve o lock exclusivo; `symlink_metadata` precisa confirmar que é socket e seu UID corresponde ao UID do runtime dir. Arquivos comuns e links simbólicos não são removidos.
- Quando o lock está ocupado, a segunda execução aguarda brevemente o socket aparecer e envia o toggle; não tenta remover o socket ativo.

## 3.3 Arquivos do patch

| Arquivo | Ação | Alteração |
|---|---|---|
| `Cargo.toml` | **MODIFICADO** | Adiciona `fs2 = "0.4.3"` para lock exclusivo de arquivo sem código `unsafe` próprio. |
| `src/instance.rs` | **NOVO** | Aquisição do lock e do socket, envio/recepção toggle, validação do diretório e limpeza do endpoint. |
| `src/main.rs` | **MODIFICADO** | Adquire instância antes de iniciar UI, registra listener, integra subscription IPC e trata `ToggleRequested` como saída graciosa. |

## 3.4 Limitações ainda a verificar

- Compilação com a versão instalada de Iced 0.14 e Rust do usuário.
- Compatibilidade de `iced::stream::channel` com o executor `thread-pool` habilitado.
- Confirmação de que a subscription permanece ativa tanto no Layer Shell quanto no fallback.
- Testar reinicialização e recuperação após encerramento anormal, deixando socket obsoleto.
- Testar comportamento se `XDG_RUNTIME_DIR` não estiver definido ou não for privado; o comportamento especificado é falhar claramente, sem fallback inseguro em `/tmp`.
- Verificar se o encerramento via segunda execução é suficientemente imediato e se o socket é removido após o encerramento.

---

# 4. Dependências e arquitetura conhecidas

| Dependência | Versão declarada | Função |
|---|---:|---|
| `iced` | `0.14.0` | UI e runtime. |
| `iced_layershell` | `0.19.1` | Layer Shell Wayland. |
| `serde` | `1.0` | Configuração tipada. |
| `toml` | `0.8` | Parser TOML. |
| `fs2` | `0.4.3` | Lock exclusivo do arquivo de instância única. |

Features Iced: `wgpu`, `wayland`, `canvas`, `image`, `svg`, `crisp`, `thread-pool`.

O executor `thread-pool` é necessário na configuração `default-features = false`, conforme erro de compilação anterior; não o remover sem decisão técnica e teste.

Estrutura antes da integração toggle:

```text
src/
├── animation.rs
├── config.rs
├── geometry.rs
├── main.rs
├── scene.rs
└── ui.rs
```

Estrutura após aplicar este patch:

```text
src/
├── animation.rs
├── config.rs
├── geometry.rs
├── instance.rs      # novo
├── main.rs          # modificado
├── scene.rs
└── ui.rs
```

Responsabilidades:

- `main.rs`: inicialização, escolha do backend, mensagens e composição da aplicação.
- `instance.rs`: mecanismo toggle IPC; manter este detalhe isolado.
- `config.rs`: carregamento, defaults e validação TOML.
- `animation.rs`: timeline e progressos de animação.
- `geometry.rs`: cálculo da geometria do painel.
- `scene.rs`: desenho do fundo e da folha.
- `ui.rs`: widgets e layouts demonstrativos.

---

# 5. Última validação conhecida

## 5.1 Resultados fornecidos pelo usuário

- `cargo check` passou para o patch de correção dos erros de tipo/lifetime antes da integração TOML, mas com warning de campos `final_width` e `final_height` não utilizados.
- Após a integração TOML, `cargo check` encontrou um erro `E0308` em `event::listen_with`, pois a closure capturava `close_on_escape` e a API esperava function pointer.
- Foi entregue correção que move a checagem de `close_on_escape` para `update()` e usa `map_event` sem captura.
- Ainda não foi fornecido resultado de `cargo check` após essa correção.
- O patch de instância única deste snapshot também ainda não foi compilado pelo usuário.

## 5.2 O que não pode ser afirmado

Não afirmar que:

- o patch toggle compila;
- layer-shell funciona em runtime;
- o fallback foi testado;
- a segunda execução efetivamente fecha a primeira;
- o socket é removido corretamente em todos os caminhos;
- animações ou performance foram validadas visualmente.

---

# 6. Próximas tarefas — ordem obrigatória

## P0 — Aplicar e validar toggle

1. Aplicar os dois arquivos do patch (`src/instance.rs` novo e `src/main.rs` alterado), conferindo o diff antes de confirmar.
2. `cargo check`.
3. `cargo test`.
4. `cargo run --release` para abrir.
5. Executar novamente `cargo run --release`; a instância existente deve fechar e a segunda execução deve terminar.
6. Executar uma terceira vez; o launcher deve abrir novamente.
7. Repetir com `cargo run --release -- --windowed` e testar a segunda execução no mesmo modo.
8. Verificar o endpoint:

```bash
stat -c '%A %a %U %n' "$XDG_RUNTIME_DIR/ali-glass.sock"
```

O socket deve ser `srw-------` / modo `600` enquanto o launcher estiver aberto. Depois do encerramento completo, o caminho deve desaparecer.

9. Verificar se não resta processo duplicado e se um socket obsoleto não bloqueia a abertura.
10. Inspecionar o diff e remover quaisquer alterações não relacionadas.

## P1 — Estabilização da Fase 1

1. Resolver warnings sem modificar strings ou formatar arquivos inteiros desnecessariamente.
2. Validar backend Layer Shell Overlay no Hyprland.
3. Validar monitor ativo, captura de teclado e fechamento por Escape/clique externo.
4. Validar fallback de janela.
5. Validar geometria, backdrop, folha e sequência de animação em runtime.
6. Atualizar próximo snapshot somente após resultados reais.

## P2 — Biblioteca real de aplicativos

Após a Fase 1 estável: modelo de aplicativo, descoberta `.desktop`, metadados, ícones reais, lançamento e pesquisa real, conforme SPEC.

## P3 — Pastas e persistência

Após P2: modelo de pastas, operações de organização, drag-and-drop e persistência da biblioteca.

---

# 7. Regras de continuidade

1. Ler a SPEC e este snapshot antes de editar.
2. Conferir o repositório real e seu estado Git; não presumir que os patches anteriores foram aplicados.
3. Fazer alterações mínimas e localizadas. Evitar mudanças em strings, nomes, comentários, formatação ou whitespace que não sejam necessárias, porque o projeto está versionado.
4. Entregar preferencialmente somente arquivos novos/modificados, preservando caminhos relativos.
5. Não sobrescrever arquivos do usuário nem gerar diffs cosméticos.
6. Não declarar compilação, teste ou execução sem evidência.
7. Manter `Cargo.lock` versionado; não adicionar dependências sem justificativa.
8. Atualizar a SPEC quando requisitos ou decisões forem alterados/aprovados.
9. Ao próximo avanço relevante, criar `03_PROJECT_STATUS.md`; não sobrescrever este ou `01_PROJECT_STATUS.md`.

---

# 8. Resumo para retomada por outra IA

O próximo trabalho deve começar integrando e validando o patch de instância única, não implementando ainda a biblioteca de aplicativos. A alteração modifica `Cargo.toml`, adiciona `src/instance.rs` e modifica minimamente `src/main.rs`: usa lock exclusivo via `fs2` em `$XDG_RUNTIME_DIR/ali-glass.lock`, socket Unix privado em `$XDG_RUNTIME_DIR/ali-glass.sock`, mensagem `TOGGLE\n`, `iced::Subscription` para entregar o evento e saída graciosa por `iced::exit()`. A dependência nova é `fs2 = "0.4.3"`.
 O patch ainda não foi compilado nem testado pelo usuário. O último `cargo check` do estado anterior encontrou `E0308` em `event::listen_with`; foi entregue uma correção, mas o resultado posterior não foi reportado. Consultar `docs/ALI_GLASS_SPEC.md` para requisitos normativos e atualizar o próximo snapshot apenas depois de validar resultados reais.
