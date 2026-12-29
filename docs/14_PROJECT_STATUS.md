# Ali Glass — Project Status 14

> **Data:** 28/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.1
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Migração da pilha de UI de **Iced 0.14 + wgpu + `iced_layershell` 0.19** para a biblioteca **Rune**, a pedido do usuário. Branch `rune-migration`.

---

## 0. Escopo e evidência

Este snapshot registra a conversão da pilha de interface/renderização para **Rune** (crates `rune` / `rune-host`), solicitada explicitamente pelo usuário ("faça uma conversão para a biblioteca 'rune'"). A mudança foi aprovada pelo usuário e por isso a SPEC foi emendada para a versão 3.1 (seção 3.2 e restrição 14), conforme a regra de documentação em `docs/WHAT.md`.

Toda a evidência abaixo foi produzida no ambiente de edição desta sessão. Nada é afirmado sem ter sido executado.

## 1. O que mudou (Iced → Rune)

| Conceito (antes, Iced) | Conceito (agora, Rune) |
|---|---|
| `iced::Application` + `iced::Settings` | `rune::AppSpec` + `Cx<S>` (estado + view) |
| `iced::widget::*` (`column`, `row`, `text`, `container`, …) | `rune::el::*` (`El`, `col`, `row`, `text`, …) |
| `iced_layershell` (crate externa) para layer-shell | Backend `wlr-layer-shell` do próprio Rune (`OverlaySpec` + `OverlayOptions`) |
| `iced_wgpu` (renderer wgpu) + plano de patch vendor para opacidade de grupo | Renderer GPU embutido do Rune; **não** há mais patch vendor em `iced_wgpu` |
| `iced::window` / fallback de janela | Janela/overlay nativo do Rune (`--windowed` preservado como fallback) |

**Dependência (Cargo.toml):**

```toml
rune = { git = "https://github.com/anomalyco/rune", rev = "7c2ba3e37e1f2ca8745ecb6fbc8a66444eed0d07" }
```

A revisão é fixada porque a API do Rune é pré-1.0 e sofre churn. Um checkout de referência do repositório Rune foi usado apenas para pesquisa de API e está em `.rune-ref/` (agora ignorado pelo git; não faz parte do build).

## 2. Arquivos alterados neste incremento

| Arquivo | Mudança |
|---|---|
| `Cargo.toml` | Remove Iced/wgpu/`iced_layershell`; adiciona `rune` (git, rev fixada). `edition = 2024`, `rust-version = 1.99`. |
| `Cargo.lock` | Regenerado para a nova árvore de dependências. |
| `src/main.rs` | Bootstrap reescrito para `AppSpec`/`Cx`; overlay layer-shell via Rune; fallback `--windowed`; integra os helpers de `scene.rs`. |
| `src/ui.rs` | As três apresentações (Ícones/Cartões/Lista) reescritas com `El`. |
| `src/scene.rs` | Composição da cena (backdrop, folha, sombras, superelipse) com `El`. |
| `src/compositor.rs` | Modelo lógico de camadas ajustado à API Rune (preservado como camada lógica independente de widgets). |
| `src/config.rs`, `src/geometry.rs`, `src/instance.rs` | Ajustes de tipos/imports para a nova pilha; lógica de configuração, geometria e instância única preservadas. |
| `src/types.rs` | **NOVO** — primitivas compartilhadas (`Rectangle`, etc.) com teste de round-trip. |
| `docs/ALI_GLASS_SPEC.md` | Emendada 3.0 → 3.1 (seção 3.2, restrição 14, histórico, resumo normativo). |
| `README.md` | Seções "Rendering stack", "Build" e "Project layout" atualizadas para Rune. |
| `.gitignore` | Ignora `/.rune-ref/` (checkout de referência da API do Rune). |
| `docs/14_PROJECT_STATUS.md` | **NOVO** — este snapshot. |

## 3. Estado de verificação

| Verificação | Resultado |
|---|---|
| `cargo check` | **Passou** — 0 erros, **0 avisos**. |
| `cargo test` | **Passou** — **28/28** testes (0 falhas). |
| `cargo build --release` | **Passou** — binário `target/release/ali-glass` (~43 MB, ELF stripped). |
| Evidência visual headless (`--snap`/`--tree`) | **Bloqueada no sandbox** — ver §5. |
| Aceitação em runtime no Hyprland | **Não executada** — requer sessão Wayland real. |

Os 28 testes cobrem: curva de easing (Bézier), geometria da folha (cap 4K, 85%→centrado, offset 25%), timing/ocultação da animação, parser de cor, config (defaults, herança, chave legada, cap 4K = 80% de UHD), modelo de camadas do compositor (backdrop independente, um renderer de apresentação por vez, header separado, opacidade de grupo, folder overlay) e round-trip de `Rectangle`/`Size`.

## 4. Funcionalidades implementadas e verificadas

- **Fundamentos visuais da Fase 1** preservados da Parte 1: backdrop translúcido de saída cheia, folha central a 80% (cap 3072×1728), superelipse, borda, sombra e highlight; animação de entrada configurável (fade do fundo, atraso, crescimento a partir de 85%, assentamento vertical, easing Bézier).
- **Configuração TOML** (XDG) inalterada em semantics: chaves ausentes herdam defaults, chaves inválidas geram aviso sem sobrescrever o arquivo.
- **Instância única** (lock `fs2` + socket Unix em `XDG_RUNTIME_DIR`, toggle por mensagem) preservada.
- **Três apresentações de amostra** (Ícones, Cartões, Lista) com dados mock, estilizadas via TOML.
- **Backend**: `auto` tenta layer-shell e cai em janela fullscreen se falhar; `--windowed` força o fallback.

## 5. Limitações e problemas conhecidos

- **Sem evidência visual nesta sessão.** O ambiente de edição não possui compositor/display Wayland nem X11. Ao executar o binário, ele passa do bootstrap (lock de instância OK) e falha apenas ao tentar conectar a um display — comportamento esperado em sandbox.
- **Flags headless do Rune** (`--snap`, `--tree`, `--html`): existem no `rune-host`, mas o caminho de captura é acoplado ao modelo de *playground/stories* do Rune, que este app (bootstrap `run_windows` simples) não registra. Uma alternativa é a API programática `App::headless_stepper` (feature `headless`, já nos default features), que exigiria integração adicional + GPU + encoder PNG. **Ficou registrada como pendência**, não implementada.
- **Opacidade pós-composição de grupo (`SheetAssemblyGroup`)**: a abordagem da SPEC 3.0 (patch vendor em `iced_wgpu`) foi descartada junto com a migração. Com o Rune, a composição de opacidade de grupo deve ser reavaliada contra a API atual do renderer do Rune antes de ser restaurada. **Não reimplementada ainda.**
- **`.rune-ref/`** é um checkout de referência da API do Rune usado só para pesquisa; está ignorado pelo git e pode ser removido a qualquer momento.

## 6. Não iniciado (fases futuras, inalterado)

Descoberta real de `.desktop`, carregamento de ícones (temas raster/SVG), lançamento de aplicativos (GIO ou equivalente), pastas/grupos, drag-and-drop, layout persistente da biblioteca, e a opacidade pós-composição de grupo descrita na seção 4.10 da SPEC.

## 7. Decisões tomadas neste incremento

1. Converter a pilha de UI para Rune conforme pedido do usuário; emendar a SPEC (3.1) em vez de manter a 3.0 desatualizada.
2. Fixar o Rune por revisão exata de git (API pré-1.0).
3. Descartar o plano de patch vendor em `iced_wgpu` (sem Iced, não se aplica); reavaliar opacidade de grupo contra o renderer do Rune.
4. Manter a arquitetura de camadas da SPEC seção 4 como camada lógica independente de widgets, expressa agora com `El`.
5. Ignorar `.rune-ref/` no git (apenas referência de API).

## 8. Próximas tarefas (ordem de prioridade)

1. **Validar em runtime no Hyprland** (sessão Wayland real): layer-shell `Overlay`, fallback `--windowed`, animação de entrada, toggle de instância única.
2. Produzir **evidência visual headless** (integrar `headless_stepper` ou usar o harness de playground do Rune) para registrar a aparência da folha/backdrop.
3. Reavaliar e implementar **opacidade pós-composição de grupo** contra a API atual do renderer do Rune, respeitando a seção 4.10 da SPEC.
4. Revisão textual dos demais trechos do corpo da SPEC que ainda citam "Iced/wgpu" (a seção 3.1 já instrui lê-los como "Rune").
5. Retomar a Fase 2+ (descoberta `.desktop`, ícones, lançamento, pastas).

## 9. Fonte de verdade atual

- Requisitos normativos: `docs/ALI_GLASS_SPEC.md` versão **3.1**.
- Snapshot de implementação mais recente: `docs/14_PROJECT_STATUS.md`.
- Build verde: `cargo check` (0 avisos), `cargo test` (28/28), `cargo build --release` (OK).
- Branch de trabalho: `rune-migration`.