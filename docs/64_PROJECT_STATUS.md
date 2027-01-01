# Status 64 — reversão das cores LaunchOS (mantendo a geometria)

- Data: 2027-01-02. Branch: `launchos`. Baseline: SPEC 3.39.
- Pedido do usuário: manter toda a geometria/sombras/arredondamentos novos e o
  background (scrim), mas **reverter as cores** da barra de pesquisa, da "pílula
  em baixo" (cápsula dos dots) e da folha.

## O que foi revertido (cores) e o que foi mantido (geometria)

- **Barra de pesquisa** — fundo volta a branco (`#FFFFFF`), opacidade original
  (day `0.52` / night `0.08`) e borda original (day `0.82` / night `0.16`); o
  conteúdo (lupa, texto, placeholder, botão "…") volta a ser derivado do tema
  (`text_secondary` / `text_primary`) em vez de branco fixo. **Mantida** a nova
  forma geométrica (pílula totalmente arredondada, lupa vetorial, botão circular,
  regra de escala 4K).
- **"Pílula em baixo" (cápsula dos dots de paginação)** — a cápsula lê a cor do
  campo de pesquisa (`[ui.search].background_color` / `border_color`), então volta
  ao branco automaticamente junto com a barra. **Mantida** a nova geometria
  (pitch ≈ 25,5 px, cápsula ≈ 72×26, raio = metade da altura).
- **Folha (`[sheet]`)** — a cor da folha **não foi alterada** pelo trabalho
  LaunchOS (o diff de tema só mudou `[background]` e `[ui.search]`). Portanto não
  há cor de folha a reverter; a folha mantém o cinza-claro / escuro de sempre.
- **Mantidos (pedidos explícitos):** geometria de tiles (raio proporcional
  ×0,23, sem moldura), sombras (rótulo, tile/card/linha), arredondamentos e o
  background/scrim preto ~30%.

## Arquivos alterados

- `config/theme_day.toml`, `config/theme_night.toml` — `[ui.search]` de volta a
  branco/opacidades originais; comentários atualizados.
- `src/ui.rs` — `search_field` usa `secondary`/`primary` do tema (lupa,
  placeholder, texto); `search_more_button` recebe a cor de primeiro plano do
  tema em vez de branco fixo.

## Verificação

- `cargo check --offline`: **0 erros, 0 avisos**.
- `cargo test --offline --release`: **79 passed, 1 failed**.
  - A única falha é `state::tests::legacy_state_without_grid_mode_loads` —
    **pré-existente e não relacionada a esta reversão** (é sobre `grid_mode`).
  - Causa raiz verificada: o teste não é hermético — `apply_session` vê
    `active_theme = "night"` e chama `reload_with_theme`, que lê a camada de
    sessão real do usuário (`~/.local/state/ali-glass/`), onde
    `grid_mode = "pages"` (escolha de sessão anterior). O teste espera o default
    `"scroll"`. Nenhuma alteração desta sessão tocou `grid_mode`, `state.rs` ou
    `config.rs`.

## Pendente

- Screenshots de verificação (SPEC 16.5) — exigem aval do usuário (ydotool).
- Decisão do usuário sobre a falha de teste pré-existente (hermetizar o teste ou
  redefinir `grid_mode` da camada de sessão).