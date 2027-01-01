# Snapshot de status 65 — reversão das cores refeita (SPEC 3.40)

**Data:** 02/01/2027 · **Branch:** `launchos` · **Baseline normativa:** SPEC 3.40

## Pedido do usuário

«as cores que citei acima, algumas não voltaram ao anterior. refaça.» — as cores citadas
na reversão anterior (Status 64) eram: **barra de pesquisa**, **cápsula dos pontos**
(«pílula em baixo») e **folha/foreground**.

## Diagnóstico: a reversão em código estava completa; o binário estava obsoleto

Auditoria completa dos caminhos de cor (`src/ui.rs`, `src/main.rs`, temas, configs do
usuário e da sessão):

- Barra de pesquisa: preenchimento/borda de `[ui.search].background_color`/`border_color`
  (tema), conteúdo com `text_primary`/`text_secondary` — sem硬code branco/azul.
- Cápsula dos pontos: lê o material da barra (`search_field`/`page_indicator`) — branca no dia.
- Folha: nunca foi alterada pela imitação LaunchOS (diff de tema confirma: só `[background]`
  e `[ui.search]` mudaram; `main.rs` sem mudanças de cor vs. HEAD).
- Scrim ~30%: mantido, como pedido.

**Causa raiz:** os temas são embutidos no executável via `include_str!`
(`src/config.rs:7-9`) e o binário release `target/release/ali-glass` estava com data
**anterior** à reversão (16:54 vs. 17:38 dos arquivos revertidos). O usuário executou o
binário antigo (vidro azul). Correção: `cargo build --release` (log em `/tmp/build_revert.log`).

Configs do usuário/sessão conferidos: nenhuma cor LaunchOS remanescente em
`~/.config/ali-glass/` nem `~/.local/state/ali-glass/` (temas do usuário são exemplos
comentados; camada da sessão contém só a diferença).

## O que mudou nesta sessão

- `target/release/ali-glass` recompilado com as cores revertidas (temas brancos embutidos);
  verificação direta: **0 ocorrências de `2C6CA5` no binário** (o antigo tinha o tema azul embutido).
- `src/state.rs` (apenas código de teste): `legacy_state_without_grid_mode_loads` era
  não-hermético — com `active_theme = "night"` o `apply_session` roteia por
  `reload_with_theme`, que resolve as camadas reais de configuração da máquina; na
  camada de sessão do usuário (`grid_mode = "pages"`) a asserção falhava mesmo com o
  código correto (79/80). O teste agora usa uma sessão sem override de tema e um valor
  configurado distinto, preservando a intenção (estado legado sem `grid_mode` mantém o
  valor configurado). Suíte: **80/80**.
- `docs/ALI_GLASS_SPEC.md` 3.39 → **3.40**: seção 7.6 (material/vídeo do tema em vez de
  vidro azul), tabela 7.8 (Pesquisa `#FFFFFF` 0.52 / borda `#FFFFFF` 0.82; parágrafo do
  backdrop realinhado ao scrim 0.30), Estado, resumo normativo e histórico.
- Nenhuma mudança de código: a reversão em `src/ui.rs` e nos temas (Status 64) estava correta.

## Mantido (conforme pedido do Status 64)

Geometria da pílula, lupa vetorial, regra de escala 4K, placeholder «Search Applications»,
sombras (rótulo/tile/card/linha), raios proporcionais dos tiles, cápsula dos pontos e o
scrim escuro ~30% do backdrop.

## Verificação

- Auditoria de código/configs: nenhum valor azul `#2C6CA5` ou branco fixo restante nos
  caminhos de cor da pesquisa/cápsula/folha.
- `cargo build --release` recompila o binário com os temas revertidos.
- **SPEC 16.5 (validação por screenshot):** pendente — a IA não toma controle da interface
  (ydotool proibido desde 2027-01-01); capturas via `scripts/capture_states.py` (mediante
  aval do usuário) ou pelo próprio usuário. Reportado explicitamente como não verificada
  visualmente nesta sessão.