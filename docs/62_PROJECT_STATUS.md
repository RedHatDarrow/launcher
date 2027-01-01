# Status 62 — comparação completa LaunchOS × Ali Glass (documento de decisão)

- Data: 2027-01-01. Branch: `launchos`. Baseline: SPEC 3.38.
- Natureza: **apenas documentação** — nenhum código, config ou SPEC alterado.

## O que foi feito

Criado `docs/COMPARACAO_LAUNCHOS_VS_ALI_GLASS.md`: comparação aspecto a
aspecto entre a interface atual e a referência LaunchOS (`LAUNCHOS_UI_REFERENCE.md`
rev. 2 + `_4K.md`), cobrindo composição, backdrop, folha, grade de apps, barra de
pesquisa, dots de paginação, cards/lista/settings, dock, pastas, menus,
multi-seleção, window-mode, paleta/materiais, tipografia, animações e interação.
Cada aspecto recebe veredicto (✅ alinhado / 🟡 desvio aprovado / 🔴 gap / ⏸
diferido / ⏭ futuro / 🅰 exclusivo) com medidas da referência, medidas do estado
atual (screenshots 01–20 + código) e o que precisa mudar.

Escopo respeitado: Settings e pesquisa por aplicativos reais ficam **diferidos**
até o polimento da interface (diretriz do usuário, 2027-01-01).

## Achados principais (gaps candidatos a mudança)

1. Raio do tile fixo (20 px) em vez de proporcional (~0,23 × ícone).
2. Pitch dos dots 18 px vs ≈25,5 px da referência.
3. Label da grade sem a sombra sutil da referência.
4. Placeholder "Search applications" vs verbatim "Search Applications".
5. Moldura branca do tile (decisão estética: manter/reduzir/remover).
6. Densidade vertical (1ª linha ≈26% da altura vs 13,5%; espaço morto abaixo no
   modo scroll) — consequência da folha; decisão do usuário.
7. Regra de escala 4K (`f(base) = base × largura/1920`) aplicada só à largura da
   pílula, lupa e botão "…"; fontes/dots/paddings fixos.
8. Chaves mortas em `[ui.icons]` (`column_spacing`, `row_spacing`,
   `tile_width`, `label_font_size`, `icon_label_spacing`) e tabela SPEC 7.3
   desatualizada.

## Verificações desta sessão

- `grep` de `ref_scale` em `src/ui.rs`/`src/main.rs`: confirmado que só a
  largura da pílula, a lupa (18×scale) e o botão "…" (28×scale) escalam.
- Medições de pixel dos screenshots 01/02/03/07 e do frame de referência
  `assets/prints/frame_00080.png` conferidas visualmente.
- Nenhuma captura de tela nova (ydotool proibido desde 2027-01-01; documento é
  de análise).

## Próximo passo

Decisão do usuário sobre os itens P0/P1 da seção 5 do documento de comparação
(moldura do tile, densidade, regra 4K, chaves mortas). Nada implementado até
decisão explícita.