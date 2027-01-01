# Status 53 — Re-captura completa de screenshots + avaliação vs SPEC 3.34 / LaunchOS

**Data:** 2027-01-01 · **Baseline:** SPEC 3.34 · **Branch:** `launchos` · **Resolução:** 3840×2160 (Escala 1.0)

> Substitui o conjunto anterior (15 capturas obsoletas, movidas para `/tmp/old_screenshots_backup`).
> Protocolo: `notify-send` + espera antes de **cada** tomada de controle da interface; `grim` para captura;
> app fechado após cada estado; `state.toml` e `config.toml` do usuário restaurados ao final.

---

## 1. Inventário — 19 estados em `.screenshots/`

| # | Arquivo | Estado | Layout | Tema |
|---|---------|--------|--------|------|
| 01 | `01_icons_day.png` | Grade de ícones (8 col) | Icons | Day |
| 02 | `02_cards_day.png` | Cartões (6 col) | Cards | Day |
| 03 | `03_list_day.png` | Linhas + chevrons | List | Day |
| 04 | `04_icons_night.png` | Grade de ícones | Icons | Night |
| 05 | `05_cards_night.png` | Cartões | Cards | Night |
| 06 | `06_list_night.png` | Linhas | List | Night |
| 07 | `07_settings_day.png` | Cartões de config (2 col) | Settings | Day |
| 08 | `08_settings_night.png` | Cartões de config | Settings | Night |
| 09 | `09_search_filtered.png` | Busca "fil" → Files+Profiler | Icons | Day |
| 10 | `10_search_empty.png` | Busca sem resultado | Icons | Day |
| 11 | `11_search_longtext.png` | Texto longo rolando no campo | Icons | Day |
| 12 | `12_icons_pages_p1.png` | Paginação página 1 | Icons | Day |
| 13 | `13_icons_pages_p2.png` | Paginação página 2 | Icons | Day |
| 14 | `14_icons_pages_p3.png` | Paginação página 3 | Icons | Day |
| 15 | `15_hover_tile.png` | Hover sobre tile | Icons | Day |
| 16 | `16_mode_tooltip.png` | Balão "Cards" no seletor | Icons | Day |
| 17 | `17_settings_one_column.png` | Settings colapsa p/ 1 coluna | Settings | Day |
| 18 | `18_search_cards.png` | Busca "fil" filtrando cartões | Cards | Day |
| 19 | `19_search_list.png` | Busca "fil" filtrando linhas | List | Day |

---

## 2. Avaliação estado a estado

### 2.1 Os quatro layouts × dois temas (01–08)
- **Icons (01/04):** grade de 8 colunas, tiles com gradiente vertical + sombra, rótulo semibold centralizado
  abaixo de cada ícone. Grade centralizada na folha. Tema night inverte fundo/Texto mantendo os gradientes.
  ✅ Corresponde à SPEC 7.2 e à referência LaunchOS (grade monocromática→colorida, rótulo abaixo).
- **Cards (02/05):** 6 colunas, cada cartão = tile gradiente + título + descrição. ✅ SPEC 7.2 / LaunchOS.
- **List (03/06):** linhas de largura total, tile + nome + categoria + chevron `›`. ✅ SPEC 7.2 / LaunchOS.
- **Settings (07/08):** grade de 2 colunas, cada cartão = tile + título + descrição + **chip de valor azul
  ancorado à direita** (respeitando padding). Cartão "Theme" interativo (Day/Night). ✅ SPEC 7.2 / 11.5.
- **Temas:** day (vidro claro `#e4e7ec`, texto escuro) e night (vidro escuro `#1E2126`, texto claro) aplicam
  consistentemente a folha, o backdrop e todos os layouts. ✅ SPEC 11 (arquivos de tema).

### 2.2 Busca (09–11, 18–19)
- **Filtragem (09/18/19):** "fil" reduz a lista a Files + Profiler nos três layouts de apresentação.
  Texto da busca **centralizado** no campo (SPEC 7.6). ✅
- **Vazio (10):** mensagem "No applications found" centralizada. ✅
- **Texto longo (11):** o texto rola/esconde dentro do campo (`single_line`), sem vazar para fora da pílula. ✅

### 2.3 Paginação (12–14)
- Modo `pages`: 3 páginas (100 apps ÷ 8×5 = 40/página → 3 páginas). Indicador de pontos na base,
  ponto ativo preenchido. Clique no ponto troca a página. ✅ SPEC 7.2 (modo pages).

### 2.4 Interações (15–17)
- **Hover (15):** tile realça (escala/tinte sutil) ao pairar. ✅
- **Tooltip (16):** balão com o nome do layout ("Cards") ao pairar no seletor. ✅ SPEC 7.2.
- **Colapso Settings (17):** com `min_card_width_inches` alto, a grade de 2 colunas colapsa para 1 coluna
  de largura total. ✅ SPEC 7.2 / 11.5 (re-fluxo por largura física).

---

## 3. Comparação com a SPEC 3.34

| Requisito SPEC | Status |
|----------------|--------|
| Backdrop + folha central (80%, superellipse, sombra) inalterados | ✅ |
| HeaderLayer: título/subtítulo esq., busca centro, seletor dir. | ✅ |
| PresentationLayer ocupa a área de conteúdo (~80% da folha) | ✅ |
| 4 layouts acessíveis + seletor com ícone ativo (inversão de cor) | ✅ |
| Busca centralizada, filtragem, empty, texto longo | ✅ |
| Paginação pages + pontos | ✅ |
| Settings 2 colunas, chip de valor à direita, colapso 1 coluna | ✅ |
| Temas day/night via `theme.toml` | ✅ |
| Estado de sessão (layout/tema/grid) persistido em XDG_STATE_HOME | ✅ (verificado em código, não visual) |

**Sem violações de SPEC observadas nas capturas.**

---

## 4. Comparação com o LaunchOS (referências)

Elementos LaunchOS replicados dentro da folha:
- **Tile de app:** quadrado arredondado (squircle) com gradiente vertical + sombra suave; glifo/letra central.
- **Rótulo:** semibold, uma linha, ellipsis quando excede.
- **Pílula de busca:** lupa vetorial + campo centralizado + botão circular "…" (abre Settings).
- **Seletor de modo:** ícones monocromáticos; ativo = pílula azul `#0A84FF` com ícone invertido.
- **Paginação:** pontos (ativo preenchido / inativo esmaecido).
- **Cartões/lista:** superfície elevada com sombra, ícone gradiente.

**Divergências deliberadas (decididas com o usuário):**
- Sem dock macOS, sem janelas separadas de settings, sem itens exclusivos do macOS — mantidos os 4 layouts
  do Ali Glass e a folha/backdrop originais.

---

## 5. Observações / pendências menores (não bloqueantes)

1. **Última linha cortada no modo scroll (01/04):** a grade rolável mostra ~5,5 linhas e corta a 6ª na borda
   inferior da folha. É o comportamento de rolagem esperado, mas visualmente a linha parcial pode parecer
   "cortada". Candidato a um fade/mask na borda se desejado.
2. **Hover de tile (15):** o realce é sutil (paint-only); difícil de perceber em screenshot estático.
3. **Estado de sessão persistido** (último layout/tema/grid) foi verificado por código/testes, não por
   re-execução visual nesta sessão.

---

## 6. Verificação técnica

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 72/72.
- Binário `target/release/ali-glass` mais novo que as fontes.
- App fechado após cada captura; `state.toml` restaurado (day/scroll, ícones padrão); `config.toml` limpo
  (`default_view = "icons"`, sem chaves órfãs).

**Conclusão:** o conjunto de 19 screenshots cobre todos os estados de interface do Ali Glass e confirma a
conformidade com a SPEC 3.34 e com o design de referência do LaunchOS, dentro do escopo acordado.