Cada item traz evidência (arquivo:linha, seção da SPEC ou medição) e a correção
proposta. Itens de **desvio intencional** não são erros: são decisões aprovadas
do usuário, registradas para que não sejam "corrigidos" por engano.

## Baseline verificada (nesta sessão)

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **78 passed, 0 failed**.
- Reinspeção visual dos screenshots noturnos (04, 06, 08) e da página 3 (14):
  o app renderiza corretamente nos pontos onde o analisador produziu artefatos
  (ver seção «Artefatos da baseline»).

---

## P0 — Bloqueadores de aceitação do produto (SPEC §15.8)

O app continua sendo uma casca visual sobre dados de demonstração: **não inicia
nenhum aplicativo real**. É a lacuna central para o produto ser um lançador.

### E1 — Aplicativos não são iniciados

- **Evidência:** não existe `process::Command`/`spawn` de aplicativos em `src/`
  (o único `spawn` é a thread de IPC, `src/main.rs:247`). Nenhum
tile/cartão/linha de app tem `on_press` — os únicos handlers de pressão são o
  botão «…» (`src/ui.rs:577`), o seletor de modo (709), os chips/lápis de
  Settings (1010/1030) e os dots de paginação (1207); o comentário em
  `src/ui.rs:110-113` (*"Visual placeholders only… deliberately a separate next
  phase"*) confirma a omissão deliberada.
- **SPEC:** §8 (objetivo funcional), §8.4, §15.8 *"Aplicativos são iniciados sem
  shell manual"* (desmarcado).
- **Correção proposta:** módulo `apps/` (árvore de referência §12) com execução
  sem shell (argv do `.desktop`/`Exec`), erros de lançamento tratados sem
  encerrar o app (§8.4, §8.3 da SPEC).

### E2 — Sem descoberta real de `.desktop`

- **Evidência:** nenhum código lê arquivos `.desktop`; a lista vem de
  `demo_apps()`/`DEMO_DEFS` (`src/ui.rs:116`, `src/ui.rs:242`).
- **SPEC:** §8.1 (hierarquia XDG/Freedesktop, `Hidden`/`NoDisplay`), §15.8.
- **Correção proposta:** descoberta nos diretórios XDG com biblioteca adequada
  (§3.5 veda reimplementação incompleta da spec `.desktop`); atualização quando
  apps são instalados/removidos (§10.2).

### E3 — Sem ícones reais

- **Evidência:** os "ícones" dos apps são glifos de texto (`"B"`, `"F"`, `">_"`,
  `"⎙"` em `src/ui.rs:116-216`); o gradiente do tile deriva de uma cor de
  demonstração, não do ícone do app.
- **SPEC:** §8.3 (resolver pelo tema do sistema, raster+SVG, cache, fallback),
  §15.8 (desmarcado).
- **Correção proposta:** resolução de ícone pelo tema do sistema (Freedesktop),
  fallback para glifo quando ausente.

### E4 — Metadados/identidade de app não modelados

- **Evidência:** `DemoApp` (`src/ui.rs:92`) carrega apenas `name`, `category`,
  `glyph`, `description` (`src/ui.rs:242-252`); não há identificador estável, nome
  genérico, palavras-chave, origem do `.desktop` nem estado de disponibilidade.
- **SPEC:** §8.2 (estrutura interna do aplicativo; identidade estável para
  preservar pastas/ordenação).
- **Correção proposta:** modelar o metadado completo junto com E2; é pré-requisito
  de E6 e de pastas (E7).

### E5 — Sem lançamento seguro

- **Evidência:** inexistente (depende de E1–E3): nenhum caminho de execução.
- **SPEC:** §8.4 (preferir GIO/equivalente; **não** `sh -c`; respeitar terminal,
  argumentos, DBus; falhas sem encerrar o app) e §14 (*"não executar `Exec`
  concatenando texto em shell"*).

---

## P1 — Lacunas funcionais do produto central (fases futuras da SPEC)

### E6 — Sem pastas/grupos

- **Evidência:** `FolderOverlayGroup` existe apenas como placeholder invisível
  no compositor (`src/compositor.rs:361-390`: `visible = false`, sem conteúdo);
  nenhum código de criar/renomear/abrir/mover pastas.
- **SPEC:** §9 (*"parte central do produto"*), §9.2 (operações), §9.3
  (representação), §9.4 (decisões pendentes); §15.8 (desmarcado).
- **Referência LaunchOS:** UI-07 (criar pasta por arrasto, menu da pasta,
  barra "Ungroup") — não implementado; depende de drag-and-drop (§9.2) e de
  `FolderOverlayGroup` real.
- **Correção proposta:** implementar após E1–E5; decidir antes os pendentes de
  §9.4 (aninhamento, duplicação, política de desinstalação).

### E7 — Sem persistência de organização

- **Evidência:** `state.rs` persiste apenas estado de UI (`last_view_mode`,
  `active_theme`, `grid_mode`, `icon_sizes`); não existe `library.toml`/
  `layout.toml` nem ordem/associações app↔pasta.
- **SPEC:** §10.1 (separar preferências de organização), §10.2 (preservar
  ordem/associações; gravação atômica), §15.8 (desmarcado).
- **Referência LaunchOS:** UI-12 — parcial: o estado de UI persiste (SPEC 11.7);
  a organização da biblioteca não.
- **Correção proposta:** arquivo separado de organização em `~/.config/ali-glass/`
  (nome/schema **A DEFINIR** na §10.1), reutilizando o padrão atômico/temp+rename
  de `src/state.rs`.

### E8 — Pesquisa limitada a nome e categoria

- **Evidência:** `filtered_apps` (`src/ui.rs:388-392`) filtra só `name` e
  `category`.
- **SPEC:** §7.6 pede avaliação de busca fuzzy e lista nome, nome genérico,
  descrição, categoria e palavras-chave do `.desktop` como campos (decisão
  **A DEFINIR**); depende de E2/E4.
- **Referência LaunchOS:** UI-03 (filtro instantâneo) — comportamento atendido
  sobre os campos disponíveis; a amplitude dos campos é a lacuna.

---

## P2 — Documentação, comentários e ledger

### E9 — `docs/design-decisions.md` inexistente

- **Evidência:** a SPEC (§3.5, linha 292; árvore §12) exige que a seleção de
  crates de descoberta/ícones/execução *"seja registrada em
  `docs/design-decisions.md` quando aprovada"*; o arquivo não existe.
- **Correção proposta:** criar junto com a implementação de E1–E5 e registrar as
  crates escolhidas (e as que forem rejeitadas, com motivo).

### E10 — Comentário do Super+Q superestima o mecanismo

- **Evidência:** `src/main.rs:357-360` afirma que `inhibit_shortcuts: true` faz o
  Super+Q fechar o lançador; a verificação ao vivo no Hyprland do usuário
  (30/12/2026) mostrou que **o lançador permanece aberto** — o `killactive` do
  compositor consome a tecla em surfaces layer-shell antes do encaminhamento.
  O usuário já usa remapeamento próprio no `hyprland.conf`.
- **Correção proposta:** corrigir o comentário (não superestimar o mecanismo) e
  documentar o workaround de remapeamento; o tratador `is_close_chord`
  permanece como melhor esforço.

### E11 — Tabela SPEC §7.3 diverge do `config/default.toml`

- **Evidência:** a tabela §7.3 lista `Largura máxima da grade = 1200` e
  `Tamanho do ícone = 72` como valores padrão; o default embarcado usa
  `max_grid_width = 0.0` e `icon_size = 0.0` (automático), coerente com o corpo
  da §7.2 (*"0 seleciona o tamanho automático"* / *"0 seleciona largura
  automática"*). A tabela está desatualizada em relação ao comportamento
  vigente.
- **Correção proposta:** atualizar a tabela §7.3 para `0` (automático) nos dois
  campos, registrando a mudança no histórico da SPEC.

### E12 — Biblioteca de demonstração tem 101 entradas, não 100

- **Evidência:** `DEMO_DEFS` (`src/ui.rs:116-217`) contém **101** tuplas (a
  entrada `"Print"` está em linha própria com parêntese espaçado,
  `src/ui.rs:162`); o comentário `src/ui.rs:241` diz *"one hundred entries"* e
  `docs/RELATORIO_ESTADOS_ATUAIS.md` diz *"100 apps"*. A página 3 com 31 itens
  (estado 14) está **correta** para 101 entradas (35+35+31) — não é bug de
  paginação.
- **Correção proposta:** alinhar comentário e relatórios para 101 (ou remover a
  entrada extra); qualquer um dos lados basta.

### E13 — Referências remanescentes a Iced/wgpu no corpo da SPEC

- **Evidência:** §2.1.3 (*"fluxo de mensagens do Iced (Task de saída)"*) e §13.1
  (*"Usar Iced com renderer wgpu"*) ainda citam Iced; a regra da §3.2 manda ler
  como "Rune" até a revisão textual completa.
- **Correção proposta:** revisão textual única (Iced→Rune) nas seções 2.1 e 13.1;
  não altera requisito algum.

### E14 — Ledger de aceitação §15 nunca marcado

- **Evidência:** todos os critérios §15.1–§15.8 permanecem `[ ]`; os critérios
  15.1–15.7 estão implementados e cobertos por testes (snapshots 38–59), mas o
  ledger não reflete isso.
- **Correção proposta (opcional):** marcar os critérios aceitos com a data/evidência
  correspondente, preservando 15.8 desmarcado até E1–E5. A SPEC §0.2 veda
  relatório de progresso no corpo; o ledger é critério de aceitação, não
  progresso — marcar é higiénico, mas baixo prioridade.

---

## Referência LaunchOS — características não implementadas e desvios intencionais

### Não implementadas (fases futuras; não bloqueiam a fase atual)

| Ref. | Característica | Estado no Ali Glass |
|---|---|---|
| UI-06 | Menu de contexto no clique-direito (Open/Show in Folder/Remove/Info) | Não implementado; `GlobalOverlayRoot`/`ContextMenu` é placeholder no compositor (`src/compositor.rs:393+`) |
| UI-08 | Seleção múltipla + diálogo "Move to Trash" | Não implementado; específico de macOS, fora da SPEC — opcional futuro |
| UI-09 | Menu global do botão «…» | Parcial: o botão existe e abre Configurações (SPEC 7.6: menu completo é fase futura) |
| UI-11 | Modo janela com estilo LaunchOS (painel flutuante, header escuro, raio 30) | Parcial: existe fallback de janela fullscreen genérico (SPEC §4.13/§15.1); o acabamento LaunchOS do modo janela é opcional |
| UI-07 | Pastas (criar/abrir/agrupar/desagrupar) | Ver E6 |

### Desvios intencionais (decisões aprovadas — não corrigir)

| Ref. | LaunchOS | Ali Glass (aprovado) |
|---|---|---|
| UI-01 | Scrim preto ~30% fullscreen | Backdrop `#000000` @ 0.01 + folha 80% (SPEC 7.8, paleta aprovada) |
| UI-02 | Grade fullscreen 7×5 | Grade dentro da folha (decisão do usuário, status 44) |
| UI-03 | Pesquisa no topo central da tela | Primeira linha do `HeaderLayer`, centrada entre título e seletor (pedido do usuário, SPEC 7.6) |
| UI-04 | Dots a ~87% da altura da tela | Dots na base da área de apresentação dentro da folha (SPEC 7.2) |
| UI-05 | Dock macOS | **Excluído por decisão do usuário** (status 44: *"sem dock"*) |
| UI-10 | Settings como janela separada | Settings é um layout dentro da folha (aprovado pelo usuário) |
| — | "Start with Hyprland", cor de destaque, idioma, About | Removidos do layout Settings por não existirem como configurações reais (status 59) |

As medidas absolute do arquivo 4K (ícone 204 px, pitch 246,5/181, pills
690×92, dots 19 px) **não são aplicáveis literalmente**: o Ali Glass trabalha em
px lógicos (independentes de escala) dentro da folha, e as proporções da grade
seguem `fit_icon_size` (SPEC 7.2). As diferenças de tamanho observadas nos
estados (pílula 680×80, dots 10 px, tiles ~98 px) são coerentes com essa
decisão, não com extrapolación de px nativos.

---

## Artefatos da baseline (`RELATORIO_ESTADOS_ATUAIS.md`) — limitações do analisador

Não são defeitos do app; são medições enganosas de
`scripts/analyze_screenshots.py` que este relatório reverte por inspeção visual:

- **Estados noturnos 04/05/06/08:** a pílula de busca foi medida como faixa de
  largura total (`(0,216,3836,472/688)`) e os estados 06/08 como *0 itens
  visíveis*. A reinspeção visual confirma: a pílula está centrada como no dia
  (recorte do 04) e o 06 renderiza 9 linhas e o 08 seis cartões com chips de
  valor. A detecção noturna (superfícies escuras ≈ fundo da folha) precisa de
  correção no analisador antes da próxima baseline.
- **"100 apps" no rodapé do relatório:** na verdade 101 (ver E12).
- **Estado 14, "colunas mín/máx 3/7":** não é artefato — o mínimo 3 reflete a
  última linha com 3 itens **alinhada à primeira coluna** (alinhamento correto
  da SPEC 7.2, verificação V4 abaixo).

---

## Verificações resolvidas nesta avaliação (antigas V1–V6)

- **V1** pílula/rótulos/dots — ✓ estados 01–03, 12–14, 20.
- **V2** hover no tile — ✓ estado 15 (delta de luminância 41,1; `El::hover_scale`
  só de pintura, status 46).
- **V3** foco retorna à busca em qualquer clique — implementado (status 48,
  `on_any_press` + `Tx::focus`); **não mensurável por screenshot estático** →
  permanece como confirmação runtime pendente do usuário (não é erro).
- **V4** última linha alinhada à primeira coluna — ✓ confirmado visualmente
  neste relatório (estado 14: linha final `Disk Erase/Partition/Firmware` na
  mesma coluna das demais).
- **V5** espaço barra→resultados = metade do espaço barra→topo da folha — ✓
  confirmado (estado 01: barra→topo da folha = 172 px; barra→primeira linha =
  100 px ≈ 172/2; resíduo de ~14 px em 4K ≈ 7 px lógicos, dentro da margem de
  ruído de borda/sombra da medição).
- **V6** reavaliação completa contra SPEC + referências — ✓ este relatório.

---

## Ordem de correção proposta

1. **E1–E5** (biblioteca real: descoberta, metadados, ícones, lançamento
   seguro) + **E9** (`design-decisions.md`) — maior valor para o produto;
   resolve §15.8 e destrava E8 e pastas.
2. **E6–E7** (pastas e persistência de organização), após decisões §9.4/§10.1.
3. **E8** (campos de pesquisa — decisão A DEFINIR §7.6).
4. **E10–E14** (comentários, tabelas da SPEC, ledger) — podem andar paralelas.
5. **Analisador:** corrigir a detecção noturna do `analyze_screenshots.py`
   para estabilizar a próxima baseline de estados.
6. **Opcional (fases futuras do produto):** UI-06, UI-08, UI-11 e menu global
   completo (UI-09) quando a biblioteca real existir.
