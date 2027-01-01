# LaunchOS UI Reference — medidas extrapoladas para monitor 4K (3840×2160) — rev. 2

> Extrapolação de `docs/LAUNCHOS_UI_REFERENCE.md` **rev. 2** (medido pixel a pixel em
> frames 1:1 de 1920×1248) para um monitor 4K UHD **3840×2160** em resolução nativa.
>
> **Regra de conversão:** fator uniforme **×2** sobre todo valor absoluto de
> comprimento (1920 → 3840 px = exatamente 2×). Valores **relativos/percentuais**
> (opacidades, âncoras em % da tela, proporções) **não** são escalados.
>
> **Aspect ratio:** o frame do vídeo é 1920×1248 (~1,54:1); 4K é 16:9. Valores
> verticais absolutos foram convertidos por ×2 e, quando fizer sentido, devem ser
> **re-ancorados pela % da altura** indicada (a coluna "âncora" usa % da origem).
> Strings de UI não mudam (verbatim).
>
> **HiDPI:** em modo 2× HiDPI os valores *lógicos* são os do documento de origem e o
> compositor escala por 2 — esta tabela vale para **pixels nativos**.
>
> ⚠ Não medir geometria nos frames zoomados do vídeo (lista de faixas no §0 do
> documento de origem); todos os valores abaixo já vêm de frames 1:1.

## Por que este arquivo existe

O documento de origem, `docs/LAUNCHOS_UI_REFERENCE.md` (rev. 2), descreve toda a UI do
LaunchOS com medidas medidas pixel a pixel em frames **1920×1248** (resolução do vídeo
original). Esse documento é a **fonte única de verdade** para layout, ordem de elementos,
estados, interações, strings e materiais.

Este arquivo **não substitui** o documento de origem: ele é uma **camada de escala**.
Ele existe porque a UI deve renderizar corretamente em monitores 4K (3840×2160), e
reutilizar os valores medidos em 1080p-pixel sem ajuste produziria elementos visualmente
pequenos demais. Em vez de reescrever a especificação inteira, este arquivo converte
**somente os valores numéricos absolutos** por um fator uniforme ×2 e registra as exceções
(valores relativos que não escalam, re-ancoragem vertical por causa do aspect ratio 16:9,
limites de largura e ajuste geométrico de grades densas).

**Hierarquia em caso de conflito:** o documento de origem decide *o que* existe (elementos,
estados, textos, comportamentos); este arquivo decide *quão grande* cada coisa é em 4K.
Se uma medida 4K aqui divergir do que uma proporção/âncora percentual implicaria, a âncora
percentual vence (ver coluna "âncora" da tabela).

## Como usar este arquivo

1. **Leia primeiro o documento de origem** (`docs/LAUNCHOS_UI_REFERENCE.md`) para a
   especificação completa: estrutura das telas, grids, menus, dock, settings, estados,
   animações e strings.
2. **Ao codificar para 4K**, use a tabela mestre abaixo como lookup: para cada valor
   absoluto (tamanhos, fontes, gaps, raios, margens) tome a coluna **4K 3840×2160 (×2)**.
3. **Preferir valores derivados em vez de hard-code**: implemente
   `f(base_px) = base_px × (output_width / 1920)`. Em 4K isso é exatamente ×2, mas a
   fórmula mantém o código correto em qualquer resolução.
4. **Valores percentuais/relativos não mudam**: opacidades, âncoras em % da tela, o
   mini-grid 2×2 das pastas, proporções de separadores etc. — use como no documento de
   origem. Quando a tabela oferecer duas opções (px absolutos vs. re-ancoragem %), a
   âncora percentual é preferida em telas com aspect ratio ≠ 1920:1248 (4K é 16:9).
5. **Respeite os limites da seção "Notas de implementação para 4K"**: tetos de largura
   (`min(medido, 85% da largura)`) e recálculo de passo para grades densas (10×5 não
   cabe com passo 493 px).
6. **Não re-extrair medidas dos frames** para "consertar" valores deste arquivo: os
   valores 1920×1248 já vieram de frames 1:1 e este arquivo é a conversão canônica.
   Mudanças na UI devem ser feitas primeiro no documento de origem (com nova revisão) e
   depois replicadas aqui.
7. **HiDPI**: em modo 2× HiDPI (lógico 1920×1080, backing store 3840×2160) use os valores
   do documento de origem — o compositor escala. Esta tabela vale para **pixels nativos**
   (backing store 4K sem escala lógica).

## Tabela mestre de conversão (×2 sobre as medidas rev. 2)

| Elemento | 1920×1248 (medido) | 4K 3840×2160 (×2) |
|---|---|---|
| Ícone do grid (squircle) | 102×102 px (raio ≈ 23%) | **204×204 px** (raio ≈ 47 px) |
| Passo horizontal de colunas (centro→centro) | ≈ 246,5 px | **≈ 493 px** |
| Passo vertical de linhas (centro→centro) | ≈ 181 px | **≈ 362 px** |
| Gap ícone→label (base do ícone → banda do texto) | ≈ 25–30 px | **≈ 50–60 px** |
| Label do ícone (fonte) | ≈ 17–18 px branco semibold | **34–36 px**, 1 linha + ellipsis |
| Âncora vertical do grid (topo da 1ª linha) | y = 168 px (≈ 13,5% da altura) | **y ≈ 336 px** ou re-ancorar em **13,5% de 2160 ≈ 292 px** |
| Barra de busca — tamanho | ≈ 345×46 px (pílula, raio = h/2) | **≈ 690×92 px** |
| Barra de busca — y do topo | ≈ 66 px (≈ 5,3%) | **≈ 132 px** ou **5,3% de 2160 ≈ 115 px** |
| Lupa (ícone interno) | ≈ 18 px | **≈ 36 px** |
| Placeholder "Search Applications" (fonte) | ≈ 17 px | **≈ 34 px** |
| Botão "…" da busca (círculo) | ⌀ ≈ 28 px | **⌀ ≈ 56 px** |
| Dots — diâmetro | ≈ 9,5 px | **≈ 19 px** |
| Dots — separação entre centros | ≈ 25,5 px | **≈ 51 px** |
| Dots — posição vertical | y ≈ 1086 (≈ 87% da altura) | **≈ 87% da altura** (percentual; ≈ 1881 px) |
| Dots — cápsula de hover | ≈ 72×26 px | **≈ 144×52 px** |
| Dock — tamanho da cápsula | ≈ 1288×107 px, raio ≈ 38 | **≈ 2576×214 px**, raio ≈ **76 px** |
| Dock — margem inferior | ≈ 6 px | **≈ 12 px** |
| Dock — ícones / espaçamento | ≈ 64 px / ≈ 12–14 px | **≈ 128 px / ≈ 24–28 px** |
| Dock — padding lateral | ≈ 28 px | **≈ 56 px** |
| Dock — indicador de execução (ponto) | ⌀ ≈ 5 px, 8 px abaixo | **⌀ ≈ 10 px**, 16 px abaixo |
| Dock — separadores verticais | ~40–50% da altura do dock | **~40–50% da altura do dock** (percentual) |
| Tooltip do dock — fonte / raio | ≈ 15 px / raio 14 | **≈ 30 px / raio 28** (balão rosa, texto escuro) |
| Menu de contexto (app) — tamanho | ≈ 207×285 px | **≈ 414×570 px** |
| Menu de contexto — altura de item / fonte | ≈ 25–26 px / 14–15 px | **≈ 50–52 px / 28–30 px** |
| Menu de contexto — corner radius | ≈ 12 px | **≈ 24 px** |
| Menu global ("…") — tamanho | ≈ 340×400 px | **≈ 680×800 px** |
| Menu global — altura de item / fonte | ≈ 34–38 px / ≈ 17 px | **≈ 68–76 px / ≈ 34 px** |
| Barra de pasta aberta — tamanho | ≈ 1628×188 px, raio ≈ 36 | **≈ 3256×376 px**, raio ≈ **72 px** (ou ~85% da largura, o que couber) |
| Barra de pasta — título (fonte) | ≈ 30 px, ≈ 55 px acima do topo | **≈ 60 px**, ≈ **110 px** acima |
| Barra de pasta — ícones internos / pitch | ≈ 85 px / ≈ 238 px | **≈ 170 px / ≈ 476 px** |
| Barra de pasta — padding interno | ≈ 60 px | **≈ 120 px** |
| Pasta (ícone) — mini-grid | 2×2, membro ≈ 40–45% do tile | **idêntico** (proporção, sem escala) |
| Badge "×" de multi-seleção | ⌀ ≈ 30 px, "×" ≈ 15 px | **⌀ ≈ 60 px**, "×" ≈ **30 px** |
| Diálogo "Move to Trash" — tamanho | ≈ 730×520 px | **≈ 1460×1040 px** |
| Diálogo — corner radius | ≈ 15 px | **≈ 30 px** |
| Diálogo — header / ícone / título / subtitle | ≈ 96 / 64 / 22 / 15 px | **≈ 192 / 128 / 44 / 30 px** |
| Diálogo — botões (Cancel, Move to Trash) | ≈ 96×34 e ≈ 130×34, raio 8 | **≈ 192×68 e ≈ 260×68**, raio **16** |
| Diálogo — checkbox "All" | ≈ 20 px + label 15 px | **≈ 40 px + label 30 px** |
| Janela Settings — tamanho | ≈ 522×790 px | **≈ 1044×1580 px** (centralizada; teto ≤ 55%×75% do output) |
| Janela Settings — corner radius | ≈ 14 px | **≈ 28 px** |
| Settings — tab bar / ícone / rótulo | ≈ 115 / 24 / 13 px | **≈ 230 / 48 / 26 px** |
| Settings — card (raio, altura de linha) | raio 12 / ≈ 56 px | **raio 24 / ≈ 112 px** |
| Settings — label de linha / valor | ≈ 16–17 / ≈ 15 px | **≈ 32–34 / ≈ 30 px** |
| Settings — header de seção (bold) | ≈ 20 px | **≈ 40 px** |
| Settings — toggle iOS | ≈ 44×26 px | **≈ 88×52 px** |
| Settings — thumbnails Display Mode | ≈ 175×100 px | **≈ 350×200 px** |
| Settings — swatches App Icon | ≈ 40 px, gap ≈ 10 | **≈ 80 px, gap ≈ 20** |
| Window mode — tamanho | ≈ 878×844 px (≈ 46%×68% do output) | **proporcional: manter %** → ≈ **46%×68% de 3840×2160 ≈ 1766×1469 px**, teto de 80% da SPEC (§5) |
| Window mode — corner radius | ≈ 30 px | **≈ 60 px** |
| Window mode — header (altura, fonte, botão "…") | ≈ 90 / 24 / 40 px | **≈ 180 / 48 / 80 px** |

## O que NÃO muda na conversão

- **Todos os textos/strings de UI** ("Search Applications", "Untitled", "Move to
  Trash", itens de menus, valores de settings etc.) — verbatim do documento de origem.
- **Opacidades e materiais** (independentes de resolução): scrim ≈ preto 30% sem
  blur; vidro de menus ≈ `#416EA9` translúcido; barra de busca ≈ `#2C6CA5` vidro;
  dock = gradiente `#0597F1`→`#B587AB` translúcido; destaque/accent `#0A84FF`;
  tooltip rosa `#E9A8DA` com texto escuro; placeholder branco ~70%.
- **Grade de ícones**: 7×5 padrão (config 10×5) — configuração, não pixel.
- **Durações de animação**: abertura ≈ 0,4–0,5 s; fechamento fade-out reverso.
- **Âncoras percentuais**: grid ≈ 13,5% da altura; busca ≈ 5,3%; dots ≈ 87%;
  window mode ≈ 46%×68% do output.
- **Layout, ordem, estados, persistência e interações**: idênticos ao documento de origem.

## Notas de implementação para 4K

1. Preferir **valores derivados**: `f(scale) = base_px × scale`, com
   `scale = output_width / 1920` (= 2 em 4K), em vez de hard-codificar.
2. Grid 10×5 em 4K com passo 493 px ocupa ≈ 4435 px e **não cabe** em 3840 px: para
   grades densas recalcular o passo como `output_width / (colunas + 1)` ≈ **349 px**
   e reduzir o ícone proporcionalmente (≈ 150–170 px) — extrapolação geométrica (o
   vídeo não mostra essa combinação em 1:1).
3. Fontes em 4K: usar os doubled sizes; testar 34 px como mínimo legível de label.
4. Sombras/bordas: escalar offsets e blur radius pelo mesmo ×2.
5. Bars/diálogos muito largos (barra de pasta ≈ 3256 px) devem ter teto em
   `min(medido, 85% da largura do output)`.

## Regenerar os frames (referência original)

```bash
ffmpeg -i assets/launchos_video.mp4 -fps_mode passthrough -start_number 1 assets/prints/frame_%05d.png
```