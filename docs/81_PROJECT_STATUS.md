# Status do projeto 81 — modo Minimalista (SPEC 3.55)

**Data:** 02/01/2027 · **Baseline normativa:** 3.55 · **Branch:** `launchos`

## O que foi pedido

Um novo modo **Minimalist**, habilitável/desabilitável no layout `settings`:

1. Quando habilitado, os **ícones de layout do canto superior direito** e o **título/subtítulo do canto superior esquerdo somem**.
2. Dentro da barra de pesquisa, **no lugar da lupa** passa a haver o **ícone do layout atual** (`Icons`, `Cards`, `List`). Clicar nele muda para o **próximo layout, exceto Settings**.
3. **À direita da barra, no lugar dos três pontos**, entra o **ícone de engrenagem** de Settings, com **o mesmo estilo** do da esquerda: clicar abre `settings`, clicar de novo volta ao layout anterior; com `settings` aberto, o botão de layout também volta ao layout anterior.
4. Os dois botões usam **o mesmo tamanho da lupa**.
5. A **cor é neutra** enquanto o botão não está em uso e passa à **cor atual de texto** (preta no dia, branca à noite) **sob o cursor — eliminando o azul**.
6. (Pedido seguinte do usuário) O **placeholder** passa a ser «Search Applications **-** Icons», com o nome do layout ativo após um traço, já que o título é eliminado no modo Minimalista.

## Implementação

### Configuração (`src/config.rs`, `config/default.toml`)

- `KEY_MINIMALIST = ["ui", "minimalist"]`; campo `UiConfig::minimalist: bool` (default `false`).
- É uma chave normal da pilha de três camadas: pode ser alterada pelo cartão do layout `settings`, sendo gravada na camada do estado atual (só a diferença) e marcada com a cor de modificação + lápis (SPEC 3.52/11.6). Nenhum arquivo de configuração do usuário precisou de migração.

### Navegação (`src/main.rs`)

Funções puras (testáveis sem `State`):

- `next_presentation_layout(mode)` — `Icons → Cards → List → Icons`; **nunca** devolve `Settings`.
- `minimalist_gear_target(mode, previous)` — abre `Settings`, ou volta ao anterior se já estiver em `Settings`.
- `minimalist_layout_target(mode, previous)` — o próximo layout de apresentação, ou o anterior quando `Settings` está aberto (mesmo comportamento da engrenagem).

Métodos de `State`:

- `previous_presentation_layout()` — lê `last_presentation_layout`. O estado de sessão já **não** registra `settings` como último layout usado (SPEC 3.22), então «voltar» nunca devolve ao painel de configuração.
- `toggle_settings_layout()` / `cycle_presentation_layout()`, chamados direto pelos `on_press` dos dois botões da barra.

### Interface (`src/ui.rs`)

- `app_header`: com `config.ui.minimalist`, o `HeaderLayer` **não** recebe `title_zone` nem `mode_switch`; as duas zonas `grow(1.0)` permanecem vazias, então a pílula de pesquisa mantém a posição central aprovada na linha.
- `search_field`: `search_bar_left` e `search_bar_right` — fora do modo Minimalista devolvem a lupa e os «…» (nada muda); no modo Minimalista devolvem o ícone do layout à esquerda e a engrenagem à direita. Ambos usam `18.0 × scale` — **o mesmo tamanho da lupa** — e o mesmo estilo, com cor **neutra** (`secondary`) e **cor atual de texto** (`primary`) no hover; o azul de seleção não é usado. Os ícones reusam `mode_icon` (`icons_grid` / `cards_stack` / `list_bars`) e a engrenagem é o mesmo glifo `\u{2699}` do seletor.
- Hover dos botões via `on_hover_change` (o hover do Rune é resolvido no hit-test e exige um alvo de ponteiro próprio — por isso cada botão é um `el()` com `on_press`, não um `El` decorativo). Estados novos em `State`: `search_layout_hovered`, `search_gear_hovered`.
- Com `settings` aberto, o botão esquerdo desenha o layout **para o qual ele volta** (`previous_presentation_layout`), coerente com a ação do clique.
- `placeholder_with_layout(base, label)` — «Search Applications - Icons»; aplicado em todos os layouts (o título continua visível fora do modo Minimalista, e o nome do layout passa a constar também na barra).
- Cartão **Minimalist** no layout `settings` (`setting_card`, glifo `\u{25A1}`, valor `On`/`Off`), com `KEY_MINIMALIST` — herdando o marcador de modificação e o lápis da pilha de camadas (SPEC 11.6).

## Verificação

| Comando | Resultado |
| --- | --- |
| `cargo check --offline` | 0 erros, 0 avisos |
| `cargo test --offline --release` | **93 passed, 0 failed** (3 novos: placeholder nomeia o layout, engrenagem alterna/volta, botão de layout cicla sem tocar `Settings`) |
| `cargo build --offline --release` | OK |

## Pendente

- **Validação visual por screenshot (SPEC 16.5):** não executada nesta rodada — `ydotool` é proibido por padrão e o usuário não pediu captura. Para conferir: `python3 scripts/capture_states.py --only 01_icons_day` com `ui.minimalist = true` no sandbox XDG do script (a config padrão do repositório), mais `08_settings_day` para ver o cartão Minimalist.