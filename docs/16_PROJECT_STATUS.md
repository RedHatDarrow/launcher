# Ali Glass — Project Status 16

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.2
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Cada um dos quatro layouts passa a ser acessível por atalho de teclado (Alt+1..4 e Ctrl+,), além do seletor de ícones no canto superior direito.

---

## 1. Objetivo do incremento

Os quatro layouts de `PresentationLayer` deviam ser alcançáveis só pelo seletor de
ícones do `HeaderLayer`. Este incremento acrescenta atalhos de teclado:

| Layout   | Atalho          |
|----------|-----------------|
| Icons    | `Alt+1`         |
| Cards    | `Alt+2`         |
| List     | `Alt+3`         |
| Settings | `Alt+4` ou `Ctrl+,` |

## 2. O que mudou

- `src/main.rs`:
  - `layout_chord(event)` — mapeia o acorde para o `ViewMode` alvo:
    `Key::Text("1".."4")` com `mods.alt`; `Key::Text(",")` com `mods.ctrl`.
    Retorna `None` para qualquer outra tecla (inclui tecla sozinha, `Super+1`,
    `Alt+5`, `Ctrl+1`).
  - `handle_chord(state, event, tx)` — unifica o tratamento de fechamento
    (`Escape` / `Super+D` / `Super+Q`, via `is_close_chord`) e a troca de layout,
    retornando `true` quando o acorde foi consumido.
  - `on_key` (AppSpec/overlay) e o `on_key_preview` da raiz passam a usar
    `handle_chord`, de modo que os atalhos funcionam na fase de captura (antes do
    campo de pesquisa) e na fase de propagação, e nos modos overlay e janela.

Nenhuma chave de configuração nova: os atalhos seguem o mesmo padrão fixo já usado
para `Escape`/`Super+D`/`Super+Q`.

## 3. Verificação performed

- **Lógica da correspondência de acordes:** réplica autônoma de `layout_chord`
  (tipos mock de `Key`/`Mods`/`KeyEvent` fiéis ao rev pinado) compilada com `rustc`
  — 11/11 casos passam (5 positivos + 6 negativos).
- **API do Rune confirmada contra o rev pinado** (`rune-core/src/keys.rs` em
  `7c2ba3e`): `Mods { shift, cmd, alt, ctrl, logo }`, `Key::Text(String)`,
  `Key::Escape`; `KeyEvent { key, mods }`.

## 4. Bloqueio de build (ambiental, anterior a este incremento)

`cargo check` / `cargo build` / `cargo test` não puderam ser executados neste
ambiente: a dependência `rune` está pinada no rev `7c2ba3e37e1f2ca8745ecb6fbc8a66444eed0d07`,
que o `cargo fetch` não localiza mais no remoto (`revision … not found`), embora o
fonte continue servido pelos endpoints raw do GitHub — foi por eles que a API acima
foi confirmada. Em uma máquina com o cache do Cargo (`~/.cargo/git`) o build deve
funcionar; caso contrário será necessário re-pin para um rev alcançável (decisão do
usuário, não tomada aqui).

## 5. Próximas tarefas (ordem de prioridade)

1. **Validar no Hyprland** (usuário): `Alt+1..4` e `Ctrl+,` trocam o layout; o
   subtítulo e o seletor de ícones acompanham.
2. Resolver o fetch da dependência `rune` (re-pin ou restaurar cache) para voltar a
   ter `cargo check`/`cargo test` verdes como evidência.
3. Itens remanescentes dos STATUS 14/15 (opacidade pós-composição de grupo,
   evidência visual headless).

## 6. Fonte de verdade atual

- Requisitos normativos: `docs/ALI_GLASS_SPEC.md` versão **3.2**.
- Snapshot de implementação mais recente: `docs/16_PROJECT_STATUS.md`.
- Build verde: **não verificável neste ambiente** (ver §4); último build verde
  registrado foi o do STATUS 15 (`cargo check` 0 avisos, `cargo test --release`
  28/28, `cargo build --release` OK).
- Branch de trabalho: `rune-migration`.