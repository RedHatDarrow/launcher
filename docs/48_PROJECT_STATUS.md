# Status 48 — foco de teclado sempre de volta ao campo de pesquisa

> **Tipo de documento:** snapshot de progresso (ver `docs/WHAT.md`).
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.30 (seção 7.6).
> **Data:** 02/01/2027.

## 1. Pedido

O usuário pediu que, **qualquer ponto/superfície/objeto/botão clicado com o mouse devolva o
foco à barra de pesquisa** — nenhuma superfície da folha pode reter o foco depois de clicada.

## 2. Implementação

- `src/ui.rs`: o campo de pesquisa recebe a chave estável `SEARCH_KEY = "ali-glass-search"`
  (`El::key`), o que permite resolvê-lo por `Tx::focus` / `Tx::focus_within` sem depender da
  ordem dos elementos.
- `src/main.rs`:
  - a raiz (backdrop em tela cheia) ganha `El::on_any_press`, um **observador de janela** que
    dispara para qualquer botão do ponteiro sobre a superfície (dentro da folha, fora dela, no
    backdrop) e roda **antes** dos tratadores do próprio clique; ele apenas marca
    `State::refocus_search`;
  - `poll` consome a marca e emite `Tx::focus(SEARCH_KEY, false)` quando o foco não está
    dentro do campo (`needs_search_focus` + `Tx::focus_within`).

### Por que o pedido de foco é adiado para o `poll`

Os observadores executam antes dos tratadores do clique. Se o foco fosse pedido no próprio
observador, o controle focável clicado (botão de modo, botão de tema, lista rolada) recuperaria
o foco logo em seguida e a política falharia. Fazendo o pedido no `poll`, ele acontece depois
dos tratadores do clique, então o foco sempre termina no campo. O pedido é suprimido quando o
foco já está dentro do campo, para não reenviar a cada quadro.

## 3. Escopo preservado

- Clique no backdrop ainda fecha o lançador quando `close_on_backdrop_click` está ativo; o
  pedido de foco é irrelevante nesse caso (o processo encerra).
- Escape, o toggle de segunda execução e os atalhos de layout permanecem inalterados.
- Nenhuma chave de configuração nova; temas, estado da sessão e geometria inalterados.

## 4. Verificação registrada

| Verificação | Resultado |
| --- | --- |
| `cargo check --offline` | 0 erros, 0 avisos |
| `cargo test --offline --release` | 71 testes, 0 falhas (novo: `search_field_focus_key_is_stable_and_unique`) |
| `cargo build --offline --release` | OK |

## 5. Pendente

- Confirmação visual/interativa no Hyprland do usuário (o `ydotool` não foi usado nesta
  alteração, conforme orientação registrada do usuário).