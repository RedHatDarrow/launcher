# Status 40 — Restyle visual LaunchOS nas superfícies de apresentação

> **Tipo de documento:** snapshot de progresso (ver `WHAT.md`).
> **Data:** 01/01/2027
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.23.

## O que mudou

A pedido do usuário, após engenharia reversa do app de referência **LaunchOS**
(site `launchosapp.com`; app baixado em `assets/` e conteúdo extraído em
`assets/`): a interface da folha passa a seguir o **estilo visual do LaunchOS**,
mantendo as tecnologias já em uso (Rust + Rune + Linux/Wayland + XDG Desktop).
O **fundo/backdrop e a folha/foreground permanecem inalterados** — apenas as
superfícies internas da folha (tiles de ícone, cartões, linhas de lista e
cartões de configurações) recebem o acabamento LaunchOS.

- **Engenharia reversa (LaunchOS):** a visão principal é uma grade estilo
  **Launchpad** — tiles de ícone quadrados arredondados (squircle) com
  **gradiente vertical** (topo mais claro, base na cor do app), glifo central,
  rótulo abaixo, **sombra suave** e **realce de hover**; estética de vidro com
  profundidade. Escopo confirmado com o usuário: **manter os 4 layouts**
  (Icons/Cards/List/Settings); o layout **Ícones** recebe o tratamento
  **completo** do LaunchOS; **Cards/List/Settings** são inspirados no LaunchOS
  mas **mantêm suas características** (cartões com texto, linhas de lista,
  cartões de configurações com chip de valor).
- **Novos helpers (`src/ui.rs`):**
  - `tile_gradient(app)` — gradiente vertical derivado da cor do aplicativo
    (topo = cor clareada 28% com branco; base = cor escurecida 10% com preto);
    **não requer chaves de configuração adicionais**;
  - `tile_shadow(opacity)` — sombra suave (`#000000`, alpha escalado com o fade
    da folha) que dá profundidade LaunchOS;
  - `tile_hover()` — realce de hover sutil (`#FFFFFF` a 10%).
- **Tratamento por layout:**
  - **Ícones (`icon_tile`):** gradiente + sombra + hover (tratamento completo
    LaunchOS) sobre o squircle existente, glifo e rótulo inalterados;
  - **Cartões (`app_card`):** ícone ganha gradiente + sombra; a superfície do
    cartão ganha sombra correspondente que a eleva da folha;
  - **Lista (`app_list_row`):** ícone ganha gradiente + sombra; a linha ganha
    sombra correspondente;
  - **Configurações (`setting_card` / `theme_toggle_card`):** ícone ganha
    gradiente (derivado da cor de superfície do seletor) + sombra; o cartão
    ganha sombra correspondente. O botão dia/noite do cartão do tema continua
    interativo.
- **O que NÃO mudou:** fundo/backdrop, folha/foreground, geometria da folha,
  cabeçalho (título/subtítulo/pesquisa/seletor de modo), estrutura dos 4
  layouts, atalhos, toggle de tema, persistência de estado, `config.toml` e
  temas (`theme_day.toml` / `theme_night.toml`). Nenhuma chave de configuração
  foi adicionada.
- **Docs:** SPEC 3.22 → 3.23 — novo parágrafo na seção 7.2 (acabamento visual
  LaunchOS), atualização do resumo normativo e do cabeçalho.

## Verificação

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **55/55** passando (mesma suíte do Status 38; o
  restyle é visual e não altera a lógica testada).
- `cargo build --release`: OK — binário `target/release/ali-glass` recompilado.
- **Espaço em disco:** o disco do usuário estava 100% cheio; `target/debug`
  (7,9 G, artefato regenerável) foi removido para liberar espaço do build de
  release. Não afeta o código nem o binário de release.
- Confirmação visual/runtime no Hyprland do usuário pendente (sem display no
  sandbox; `ydotool` não usado, conforme orientação do usuário). O acabamento
  LaunchOS (gradiente/sombra/hover nos tiles e sombras nas superfícies) deve
  ser confirmado visualmente pelo usuário.