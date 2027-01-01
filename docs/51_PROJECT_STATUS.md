# Status 51 — espaçamento pesquisa → apresentação derivado da folha (SPEC 3.33)

**Data:** 02/01/2027
**Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.33
**Branch:** `launchos`

## Pedido do usuário

> "em todos layouts, faça com que o espaço entre a barra de pesquisa e os
> objetos fruto da pesquisa tenham metade do espaço que tem entre a barra de
> pesquisa e o limite da folha."

## Situação anterior

O `ContentLayer` (`src/main.rs`, `sheet()`) separava o `HeaderLayer` do
`PresentationLayer` com `layout.section_spacing` (default `24.0`, valor fixo),
independentemente de onde a pílula de pesquisa realmente fica na folha. Em
telas grandes a distância entre a barra e o topo da folha é muito maior que
`24`, então a barra não ficava a um terço do espaço superior.

## Correção

- `src/main.rs` (`sheet()`): novo espaçamento derivado da geometria
  consolidada:

  ```text
  espaço_acima_da_busca = altura_da_folha_consolidada · padding_top
                          + máx(0, (altura_do_cabeçalho − altura_da_pílula) / 2)
  espaço_apresentação   = espaço_acima_da_busca / 2
  ```

  A pílula fica centrada verticalmente dentro da linha única do `HeaderLayer`,
  por isso a sobra da linha acima da pílula entra na conta. Os dois termos
  usam a geometria **consolidada** (não a animada), então o espaçamento não
  varia durante a animação de entrada.
- O orçamento vertical da `PresentationLayer` (`altura_de_conteúdo −
  altura_do_cabeçalho − espaço_apresentação`, com piso `0`) usa o mesmo
  valor: a grade absorve o espaço restante e continua limitada à folha.
- Altura do cabeçalho: mantém a medição em runtime (`Tx::header_height`) com a
  estimativa por fontes apenas no primeiro quadro; a estimativa agora é
  `máx(bloco_título+subtítulo, altura_da_pílula)` (a pílula é o item mais alto
  da linha).
- `src/config.rs` + `config/default.toml`: `layout.section_spacing` passa a
  **descontinuado/ignorado** — mantido no schema para que arquivos de
  configuração existentes (inclusive o `config.toml` do usuário) continuem a
  desserializar sem aviso. Nenhuma chave nova; nenhuma migração necessária.
- A regra vale para os quatro layouts, pois o `ContentLayer` é único e comum a
  `icons`, `cards`, `list` e `settings`.

## Verificação (executada nesta sessão)

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: passou (suíte completa, sem testes novos —
  a mudança é puramente de layout).
- `cargo build --offline --release`: OK — binário
  `target/release/ali-glass` recompilado.
- Confirmação visual no Hyprland do usuário pendente (ydotool não usado, por
  orientação).

## Pendências

- Confirmação visual: a distância barra → grade deve ser exatamente a metade
  da distância barra → topo da folha, nos quatro layouts.
