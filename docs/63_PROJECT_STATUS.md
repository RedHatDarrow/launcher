# Status 63 — fidelidade visual LaunchOS (background + interface)

- Data: 2027-01-01. Branch: `launchos`. Baseline: SPEC 3.38 → **3.39**.
- Natureza: código + config + SPEC. Pedida pelo usuário: «desconsidere o background
  atual e tente imitar o melhor possível o LaunchOS».

## O que foi feito (código)

Fidelidade visual LaunchOS aplicada a toda a interface, mantendo Rust + Rune +
Wayland + XDG e a identidade da folha/foreground:

1. **Raio do tile proporcional** — `tile_corner_radius(icon) = icon × 0.23`
   (`TILE_CORNER_FACTOR`), substituindo o raio fixo por layout.
2. **Tile sem moldura** — removida a borda branca (`icon_tile` sem `.border`); os
   ícones da referência não têm borda, a profundidade vem do gradiente + sombra.
3. **Sombra sutil nos rótulos** — `text_shadow` no label da grade.
4. **Indicador de páginas** — `page_indicator_geometry(scale)`: ponto ~9,5px,
   passo ~25,5px, cápsula ~72×26, escalado pela regra 4K.
5. **Barra de pesquisa** — vidro **azul** `#2C6CA5` com **conteúdo branco** nos dois
   temas (texto sólido, placeholder ~70%, lupa ~85%, anel «…» ~35%); **todas as
   medidas internas escalam pela regra 4K** (`ref_scale = largura/1920`, clamp
   0.5–4) — fonte, paddings, raio, lupa e `search_pill_width`.
6. **Placeholder verbatim** — «Search Applications» (`config/default.toml`).
7. **Backdrop → scrim ~30%** — `opacity 0.30` nos dois temas (era 0.01 quase
   transparente), o scrim escuro medido do LaunchOS.

`src/ui.rs`: `tile_corner_radius`, `page_indicator_geometry`, `ref_scale`,
`search_pill_width`, `search_field` (vidro azul + branco), `icon_tile` (sem moldura,
raio proporcional, label com sombra). `src/main.rs`: `ref_scale` propagado à
apresentação. `config/theme_day.toml` + `config/theme_night.toml`: busca azul, scrim
0.30. `config/default.toml`: placeholder.

## Validação contra a referência (não é chute)

Os valores batem com `docs/LAUNCHOS_UI_REFERENCE.md`:
- **UI-01 (linha 72):** «Scrim medido: escurecimento ≈ preto a ~30% de opacidade» →
  `opacity 0.30`.
- **UI-03 (linha 129):** «Fill: azul translúcido medido (44,108,165) ≈ #2C6CA5» →
  `background_color = "#2C6CA5"`.
- **UI-03 (linha 132):** «lupa branca ≈ 18px, opacidade ≈ 85%» → lupa branca 0.85.

## Verificações desta sessão

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **80/80** passaram (78 baseline + 2 novos:
  `tile_corner_radius_is_proportional_to_the_icon`,
  `page_indicator_geometry_follows_the_reference_and_scales`).
- `tomllib`: `config/default.toml`, `theme_day.toml`, `theme_night.toml` válidos;
  busca `#2C6CA5`, scrim `0.30`, placeholder «Search Applications» confirmados.

## Pendente / a confirmar pelo usuário

- **Validação visual por screenshot** (SPEC 16.5): exige tomada de interface
  (ydotool, proibido por padrão). A captura deve ser feita com o script
  `scripts/capture_states.py` (aviso `notify-send` + timeout + fechar app) ou pelo
  usuário. **Nenhuma captura nova foi feita nesta sessão.**
- **Background:** a folha/foreground foi preservada (identidade Ali Glass); só o
  backdrop mudou para o scrim ~30%. Se o usuário quiser o fundo antigo (0.01), basta
  reverter `opacity` nos temas.
- **Chaves mortas** em `[ui.icons]` (P1 da comparação) não foram removidas nesta
  sessão (cleanup não visual).