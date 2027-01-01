# LaunchOS × Ali Glass — comparação completa da interface (base para decisões)

- Data: 2027-01-01.
- Baseline normativa: **SPEC 3.38** (`docs/ALI_GLASS_SPEC.md`).
- Fontes comparadas:
  - `docs/LAUNCHOS_UI_REFERENCE.md` (rev. 2, medidas 1080p pixel a pixel);
  - `docs/LAUNCHOS_UI_REFERENCE_4K.md` (extrapolação ×2 para 3840×2160);
  - `docs/RELATORIO_ESTADOS_ATUAIS.md` (medições de pixel dos 20 estados) e
    `.screenshots/01..20*.png` (inspeção visual direta);
  - código atual: `src/ui.rs`, `config/default.toml`, `config/theme_day.toml`,
    `config/theme_night.toml`.
- **Escopo definido pelo usuário (2027-01-01):** a implementação do layout
  Configurações e da pesquisa por aplicativos reais fica **diferida** até a
  interface estar polida. Este documento compara a interface atual com a
  referência **em todos os aspectos** (grade, cores, alinhamento, materiais,
  tipografia, interação) para decidir o que precisa mudar.

## 0. Como ler

Veredicto por aspecto:

| Símbolo | Significado |
|---|---|
| ✅ | Alinhado com a referência (medidas/proporções conferem) |
| 🟡 | Desvio intencional aprovado (SPEC/pedido do usuário) — não é defeito |
| 🔴 | Gap: diferença não planejada, candidata a mudança no polimento |
| ⏸ | Diferido pelo usuário (Settings, pesquisa real) |
| ⏭ | Fase futura já prevista na SPEC (pastas, dock, menus, multi-seleção) |
| 🅰 | Exclusivo do Ali Glass (sem contraparte na referência) |

Medidas: a referência mede em pixels de frame 1920×1248 (≈1 px lógico). A
máquina do usuário renderiza **3840×2160 físicos com escala 2.0 → 1920×1080
lógicos**; portanto a coluna "atual" compara em pixels lógicos (mesma base da
referência 1080p).

## 1. Resumo executivo

| Bloco | Veredicto dominante |
|---|---|
| Composição geral (folha × fullscreen) | 🟡 identidade aprovada |
| Backdrop/scrim | 🟡 aprovado (SPEC 4.2/7.8) |
| Grade de apps (proporções) | ✅ pitch, ícone, label, última linha, hover |
| Grade (raio do tile, densidade vertical, sombra do label) | 🔴 3 gaps menores |
| Barra de pesquisa (tamanho, lupa, botão) | ✅ |
| Barra de pesquisa (posição, alinhamento, fill, string) | 🟡 + 1 gap menor (string) |
| Dots de paginação | ✅ diâmetro/ativo/hover; 🔴 pitch apertado |
| Cards / Lista | 🅰 consistentes com materiais LaunchOS |
| Settings | ⏸ |
| Dock, pastas, menus, multi-seleção, window-mode-produto | ⏭ |
| Paleta/materiais/tipografia | 🟡 aprovado; 🔴 regra 4K aplicada só em parte |

**Conclusão:** a identidade (folha + cabeçalho + temas) é desvio aprovado e não
deve ser "corrigida" para parecer LaunchOS. Os gaps reais de polimento são
pequenos e locais: raio proporcional do tile, pitch dos dots, sombra sutil do
label, string verbatim do placeholder, e a regra de escala 4K aplicada só à
largura da busca. Detalhes e prioridades na seção 6.

## 2. Comparação aspecto a aspecto

### 2.1 Composição e estrutura de tela

| | LaunchOS (UI-01/02) | Ali Glass atual | Veredicto |
|---|---|---|---|
| Estrutura | Fullscreen: grade, busca e dots flutuam direto sobre o scrim; **sem folha/cartão** | Folha (80% da tela, superellipse, sombra, borda) sobre backdrop quase transparente; conteúdo dentro da folha | 🟡 |
| Cabeçalho | Inexistente | `HeaderLayer`: título à esquerda, busca ao meio, seletor de modo à direita (pedido do usuário) | 🟡 / 🅰 |
| Dock | Dock próprio na base (UI-05) | Não existe | ⏭ |

A folha é a identidade visual do projeto (SPEC §1.2, §4.3, §7.1, aprovada pelo
usuário). **Não mudar.** As consequências geométricas (âncoras diferentes) são
apontadas adiante como efeitos, não como defeitos.

### 2.2 Backdrop / scrim

| | LaunchOS | Ali Glass atual | Veredicto |
|---|---|---|---|
| Scrim | Preto ≈30% de opacidade, sem blur (frame 00011–00030) | Preto `#000000` opacidade `0.01` (99% transparente), fade 750 ms | 🟡 |
| Blur/vibrancy | Nenhum (wallpaper nítido) | Opcional via Hyprland (SPEC 7.9); folha elegível ao blur (alpha 0.95) | 🟡 |

Aparece mais desktop no Ali Glass por decisão de paleta (SPEC 7.8). O tema
*night* cobre ambientes claros. **Não mudar.**

### 2.3 Folha / foreground

| | LaunchOS | Ali Glass atual | Veredicto |
|---|---|---|---|
| Superfície | — (sem folha) | `#e4e7eC` opacidade 0.95, superellipse (expoente 4.4), borda branca 0.72, sombra 6 camadas, brilho superior | 🅰 |
| Geometria | — | 80% da saída, teto 3072×1728, padding 10%/borda (SPEC 5.2/5.4); medido: folha física (384,216)–(3456,1944) = 1536×864 lógicos em 1920×1080 ✓ | 🅰 / ✅ (SPEC) |

### 2.4 Grade de aplicativos (UI-02)

| Aspecto | LaunchOS (medido 1080p) | Ali Glass atual (lógico, 7×5 auto) | Veredicto |
|---|---|---|---|
| Colunas × linhas | 7×5 padrão (config 10×5) | 7×5 padrão (`[ui.icons] columns/rows`) | ✅ |
| Tamanho do ícone | 102 px (squircle) | auto: `content_width / (7 × 2.42)` ≈ 72 px; configurável pelo cartão de Settings | ✅ proporção / 🟡 absoluto menor (consequência da folha) |
| Pitch horizontal | ≈246,5 px (ícone/pitch = 0,414) | `icon × 2.42` (0,413) | ✅ |
| Pitch vertical | ≈181 px (ícone/pitch = 1,77) | `icon × 1,77` | ✅ |
| Raio do squircle | ≈23% do lado (23 px em 102) | `icon_corner_radius = 20` **fixo** → 27,8% com ícone 72; 13,8% se o ícone crescer | 🔴 (raio não proporcional) |
| Moldura do ícone | Nenhuma (ícone real macOS) | Borda branca opacidade 0,68 (SPEC 7.3) | 🔴/🟡 decisão estética |
| Profundidade | Ícone real (sem sombra própria no frame) | Gradiente vertical + sombra suave + realce hover (SPEC 7.2) | ✅ (estilo LaunchOS adaptado a tiles sintéticos) |
| Label | ≈17–18 px, branco, **semibold**, sombra sutil, 1 linha + ellipsis | `icon × 0,175` (≈12,7 px em ícone 72; ref 0,171 ✓), semibold (600), 1 linha + ellipsis, **sem sombra** | ✅ proporção/peso; 🔴 sombra sutil ausente |
| Última linha | Empacada a partir da esquerda (pasta "Utilities/Other/Games" à esquerda no frame 00080) | Linha incompleta ocupa a largura total da grade; primeiro item alinhado com as demais (pedido do usuário) | ✅ |
| Centralização do bloco | Centro da tela | Centro da área de conteúdo da folha | ✅ (dentro da folha) |
| Preenchimento | Linha a linha, esquerda→direita | Igual | ✅ |
| Hover | Ampliação ≈3–6% + sombra | `hover_scale(1.06)` + sombra mais profunda + realce (paint-only) | ✅ |
| âncora vertical da 1ª linha | y ≈ 168 px ≈ 13,5% da altura; 5 linhas preenchem a tela | ≈26% da altura (folha + padding + cabeçalho + meia folga); sobra espaço morto abaixo no modo scroll (screenshot 01) | 🔴 densidade (decisão) |
| Pastas (tile azul-vidro com mini-grid 2×2) | UI-07 | Não implementado | ⏭ (SPEC §9) |

### 2.5 Barra de pesquisa (UI-03)

| Aspecto | LaunchOS (medido) | Ali Glass atual | Veredicto |
|---|---|---|---|
| Tamanho | ≈345×46 pílula (raio = h/2); 4K: 690×92 | Largura `345 × ref_scale` (≈345 lógicos ✓; medido 340×40); altura = font 16 + 2×14 | ✅ largura; 🟡 altura levemente menor |
| Posição | Topo central da tela (y ≈ 5,3%) | Primeira linha do cabeçalho, ao meio (pedido do usuário) | 🟡 |
| Fill | Vidro azul `#2C6CA5`-ish | Tema: branco `#FFFFFF` 0,52 (day) / vidro escuro (night) | 🟡 (tema já permite vidro azul sem código) |
| Texto | Placeholder à esquerda da lupa, branco 70% | Texto **centralizado** (pedido do usuário), cor do tema | 🟡 |
| Lupa | Branca ≈18 px | Vetorial (anel + cabo), `18 × ref_scale` | ✅ |
| Botão "…" | Círculo ≈28 px, anel branco 35% | Círculo `28 × ref_scale`, anel accent 0,55, abre Settings | ✅ forma; ⏭ menu global |
| String | "Search Applications" (verbatim) | `search_placeholder = "Search applications"` | 🔴 (caixa differe do verbatim) |
| Foco | — (não observável) | Qualquer clique devolve o foco ao campo (SPEC 7.6) | 🅰 |

### 2.6 Dots de paginação (UI-04)

| Aspecto | LaunchOS (medido) | Ali Glass atual | Veredicto |
|---|---|---|---|
| Diâmetro | ≈9,5 px (4K: 19) | 10 px | ✅ |
| Pitch (centro a centro) | ≈25,5 px (4K: 51) | 18 px (gap 8 + dot 10) | 🔴 apertado |
| Ativo/inativos | Branco sólido / branco 40% | Cor de texto do tema: sólida / 40% | ✅ (cor coerente com paleta) |
| Hover | Cápsula de vidro ≈72×26 | Cápsula px16/py8/radius17 (≈26 alta) com materiais da busca | ✅ |
| Posição | y ≈ 87% da altura | Base da área de apresentação (dentro da folha) | 🟡 (consequência da folha) |
| Navegação | Swipe horizontal | Roda do mouse + clique no dot | 🅰 |

### 2.7 Cards, Lista e Settings

| Layout | Referência LaunchOS | Ali Glass atual | Veredicto |
|---|---|---|---|
| Cards | Não existe | Grade 3 colunas de cartões (ícone gradient + nome + descrição + categoria), vidro branco 0,42 + sombra | 🅰 (materiais LaunchOS coerentes) |
| List | Não existe | Linhas compactas (ícone + título + categoria + `›`), vidro 0,48 | 🅰 |
| Settings | Janela branca 522×790, 5 abas, cards `#F5F5F7` (UI-10) | Grade de cartões 2 colunas dentro da folha (chip de valor à direita, lápis de gravação) | ⏸ (diferido pelo usuário) |

### 2.8 Componentes LaunchOS não implementados (fases futuras da SPEC)

| ID | Componente | Situação no Ali Glass |
|---|---|---|
| UI-05 | Dock (cápsula gradiente azul→rosa, ícones, tooltip rosa, drop alvo) | ⏭ fora da árvore de camadas atual; sem chave de config |
| UI-06 | Menu de contexto de app (Open/Show in Finder/…/Uninstall) | ⏭ SPEC 4.9 reserva ponto de composição |
| UI-07 | Pastas (criar por drag, renomear, barra horizontal, ungroup) | ⏭ SPEC §9 + `FolderOverlayGroup` na arquitetura |
| UI-08 | Multi-seleção (Cmd) + diálogo "Move to Trash" | ⏭ |
| UI-09 | Menu global do botão "…" (Sort By/Display Mode/…) | ⏭ hoje "…" abre Settings |
| UI-11 | Modo Window como painel flutuante arrastável (vidro claro, header escuro) | 🟡 hoje o fallback de janela é fullscreen técnico, não recurso de produto |
| UI-12 | Persistência (layout Custom, dock, contagem de páginas) | 🅰 estado de interface em `XDG_STATE_HOME` (SPEC 11.7); organização ainda ⏭ (§10) |

### 2.9 Cores e materiais

| Elemento | LaunchOS | Ali Glass | Veredicto |
|---|---|---|---|
| Accent/seleção | `#0A84FF` | `#0A84FF` (pílula do modo ativo, seleção da busca) | ✅ |
| Texto | Branco (scrim escuro) | `#25292F` dia / claro night (folha clara) | 🟡 |
| Materiais | Vidros dependentes do wallpaper (amostras: busca `#2C6CA5`, menus `#416EA9`, dock gradiente) | Vidros fixos por tema (branco 0,42–0,52; folha 0,95) | 🟡 |
| Tooltip rosa `#E9A8DA` | Dock | Não existe (tooltip do seletor usa estilo do Rune) |  |
| Tema night | — (scrim já escuro) | Variante escura completa (geometria igual) | 🅰 |

### 2.10 Tipografia

| Elemento | LaunchOS | Ali Glass | Veredicto |
|---|---|---|---|
| Label da grade | 17–18 px semibold + sombra sutil | `0,175 × ícone` semibold; sem sombra | ✅ proporção / 🔴 sombra |
| Placeholder/busca | 17 px regular | 16 px regular | ✅ |
| Título | — | 29 px + subtítulo 14 px | 🅰 |
| Regra 4K `f(base) = base × largura/1920` | Aplicada a **todo** comprimento absoluto | Aplicada só a: largura da pílula, lupa, botão "…" | 🔴 (inconsistência em telas 3840 lógicos) |

### 2.11 Animações de entrada/fechamento

| | LaunchOS | Ali Glass atual | Veredicto |
|---|---|---|---|
| Abertura | ≈0,4–0,5 s coreografada: ícones fade+scale → scrim escurece → busca fade → dock sobe | Grupo folha: backdrop fade 750 ms; folha escala 0,85→0,95→1 com assentamento vertical e delay 250 ms | 🟡 aprovado (SPEC §6) |
| Fechamento | Fade-out reverso | Esc/clique backdrop/segunda chamada encerram | 🟡 |

### 2.12 Interação

| | LaunchOS | Ali Glass atual | Veredicto |
|---|---|---|---|
| Hover tile | Scale 3–6% + sombra | 6% paint-only + sombra + realce | ✅ |
| Hover dots | Cápsula de vidro | Cápsula com materiais da busca | ✅ |
| Clique fora | — | Fecha quando `close_on_backdrop_click` | 🅰 |
| Foco | — | Sempre volta ao campo de busca (SPEC 7.6) | 🅰 |
| Atalhos de layout | — | Alt+1..4 / Ctrl+, (atalhos próprios) | 🅰 |

## 3. Medições do estado atual (máquina do usuário, 2027-01-01)

Capture 3840×2160 físicos, escala 2.0 (lógicos 1920×1080):

| Medida | Valor observado | Referência 1080p | Δ |
|---|---|---|---|
| Folha | 1536×864 lógicos (80% da saída) | — (sem folha) | — |
| Barra de busca | ≈340×40 lógicos, centrada na linha do cabeçalho | 345×46 topo central | largura ✅, altura −6 px |
| Ícone da grade | ≈72 lógicos, pitch ≈175 | 102, pitch 246,5 | proporção idêntica; absoluto menor (folha) |
| Label | ≈12,7 lógicos semibold | 17–18 semibold | proporção idêntica |
| Dots | ⌀10, pitch 18 | ⌀9,5, pitch 25,5 | pitch −7,5 px |
| 1ª linha da grade | ≈26% da altura | 13,5% | consequência folha+cabeçalho |
| Cards | 3 colunas, cartão 255 | — | — |
| Settings | 2 colunas, chip de valor à direita | — (janela externa) | ⏸ |

## 4. Inconsistências secundárias (config/código/SPEC) achadas na comparação

1. **Chaves mortas em `[ui.icons]`:** `column_spacing`, `row_spacing` (só o
   branch de fallback), `tile_width`, `label_font_size` e `icon_label_spacing`
   não são consumidos pelo renderer (o código deriva pitch e label dos fatores
   da referência). A tabela da SPEC 7.3 ainda lista valores antigos
   (`max_grid_width 1200`, `icon 72`, `label 13`, …) que divergem do
   `default.toml` atual (`0`, `0`, derivado). Decidir: remover as chaves mortas
   ou make-as efetivas, e atualizar a tabela 7.3.
2. **Regra 4K parcial:** `ref_scale` só multiplica largura da pílula, lupa e
   botão. Em uma saída de 3840 lógicos, fontes/paddings/dots ficariam com
   tamanho de 1080p dentro de uma pílula 2× — internamente incoerente com a
   regra `f(base) = base × largura/1920` do documento 4K.
3. **String verbatim:** placeholder atual "Search applications" vs
   "Search Applications" do verbatim da referência.

## 5. O que precisa mudar — proposta priorizada

**P0 — polimento visual (escopo atual, baixo risco):**

1. **Raio do tile proporcional** (`≈0,23 × ícone`, com teto) em vez de 20 fixo
   — o squircle acompanha o tamanho escolhido em Settings e o auto da grade
   (gap 2.4, "raio").
2. **Pitch dos dots ≈25,5 lógicos** (gap ≈15,5 com dot 10) — espaçamento da
   referência UI-04.
3. **Sombra sutil no label** da grade (texto com leve drop shadow), como o
   frame 00080.
4. **Placeholder verbatim** "Search Applications" no `default.toml` (o usuário
   continua podendo trocar no config).
5. **Decisão estética: moldura do tile.** Manter (identidade de vidro) ou
   remover para fidelidade LaunchOS. Recomendação: manter com opacidade menor
   (0,35–0,45) ou remover; é gosto — perguntar.
6. **Densidade vertical:** decidir se o espaço morto abaixo da grade no modo
   scroll deve ser reduzido (a grade já mostra todas as linhas que cabem; o
   vazio vem do viewport rolável + âncora). Recomendação: manter a âncora
   (consequência da folha) e tratar no polimento only se o usuário quiser
   grade mais alta.

**P1 — consistência (não visual imediato):**

7. Aplicar a regra `ref_scale` a **todos** os comprimentos absolutos (fontes,
   paddings, dots, cápsula, cards, lista, settings) OU documentar na SPEC a
   decisão de trabalhar só em px lógicos (nesta máquina escala 2.0 torna a
   questão invisível, mas uma saída 3840 lógicos quebraria a proporção).
8. Pente-fino `[ui.icons]`: remover chaves mortas ou efetivá-las; atualizar a
   tabela SPEC 7.3 para refletir `default.toml` + fatores derivados.

**P2 — diferido/futuro (fora deste polimento):** Settings real, pesquisa real
(`.desktop`), pastas (UI-07), dock (UI-05), menus de contexto/global (UI-06/09),
multi-seleção (UI-08), window-mode como recurso (UI-11).

## 6. Perguntas em aberto para o usuário

1. Moldura branca do tile: manter, reduzir opacidade ou remover?
2. Densidade vertical: a grade deve subir/preencher mais (âncora menor) ou a
   âncora atual (consequência da folha + regra de espaçamento do usuário) fica?
3. Regra 4K: aplicar `ref_scale` a todos os comprimentos absolutos ou fixar a
   decisão em "px lógicos" na SPEC?
4. Chaves mortas de `[ui.icons]`: remover ou efetivar?

Até decisão explícita, nada da seção 5 é implementado.