# Ali Glass — Project Status 18

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.2
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Clique no backdrop (fora da folha) encerra o launcher, como Esc.

---

## 1. Solicitação do usuário

"quando é clicado fora da folha central, no backdrop, deveria encerrar da mesma
forma que apertando ESC".

## 2. Situação anterior

O comportamento já era normativo na SPEC (4.2 passo 3, 4.12 item 5, 11.5
`close_on_backdrop_click`, default `true`) e o campo existia em
`LauncherConfig` (`src/config.rs`) e em `config/default.toml`, mas **não havia
nenhum tratador**: nenhum clique no backdrop encerrava o launcher. Além disso,
o módulo `src/compositor.rs` (que continha um `BackdropInput` com
`EventPolicy::CloseOnBackdropClick`) estava `#[allow(dead_code)]` e fora da
caminho de renderização do Rune — o backdrop real é a raiz da view em
`src/main.rs::view()`.

## 3. O que foi feito

### `src/main.rs`

- **`view()` — raiz (backdrop):** `on_press(|s, tx| ...)` que chama
  `quit_app(tx)` quando `s.config.launcher.close_on_backdrop_click`. A raiz é o
  backdrop em tela cheia; como o hit-test do Rune sobe pela árvore até o
  ancestor pressionável mais próximo (`flat_core::flat::hit_pressable`), um
  clique fora da folha chega à raiz e fecha — exatamente como `Esc` (SPEC 4.2).
- **`sheet()` — absorvedor:** `on_press(|_s| {})` na folha. Cliques na
  superfície da folha (regiões sem descendente interativo) param no absorvedor
  e **não** borbulham até o handler de fechamento da raiz (SPEC 4.12 item 4:
  "a folha recebe eventos nas regiões de sua superfície que não pertençam a um
  descendente interativo"). Descendentes interativos (botões do seletor de
  layout, campo de busca) mantêm seus próprios handlers, que ganham do
  absorvedor no hit-test.

### `src/config.rs`

- Teste de regressão `backdrop_close_is_enabled_by_default_and_survives_partial_config`:
  `close_on_backdrop_click` defaulta a `true` e sobrevive a configs parciais
  que sobrescrevem outras chaves de `[launcher]`.

## 4. Evidência

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: **34/34** passaram (33 anteriores + 1 novo).
- `cargo build --release`: OK — binário `target/release/ali-glass` recompilado.

## 5. Limites

- **Testado em runtime (Hyprland):** pendente — requer interação do usuário
  (por orientação, `ydotool` não é usado sem aviso prévio). O encerramento por
  backdrop usa o mesmo `quit_app` já verificado do caminho do `Esc` e do toggle
  por segunda chamada.
- O absorvedor da folha não interfere no foco do campo de busca: cliques no
  campo atingem o próprio `text_input`, que é focável por conta própria.

## 6. Próximas tarefas (ordem de prioridade)

1. **Usuário verificar no Hyprland:** clique no backdrop fecha o launcher;
   cliques dentro da folha (fundo, cabeçalho, espaços vazios) não fecham;
   botões e busca seguem funcionando.
2. Se algum clique dentro da folha fechar indevidamente: o próximo passo é
   confirmar o alcance do absorvedor (nós `inert`/`disabled` não participam do
   hit-test — verificar nenhum nó da folha está assim marcado).
3. Fases futuras da SPEC (descoberta real de `.desktop`, ícones, lançamento de
   apps, pastas/grupos) permanecem não iniciadas.