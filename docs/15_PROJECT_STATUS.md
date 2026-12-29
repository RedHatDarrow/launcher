# Ali Glass — Project Status 15

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.2
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Quarto layout de apresentação (**Settings**), subtítulo do cabeçalho ligado ao layout ativo e seletor de modo só com ícones. SPEC emendada 3.1 → 3.2.

---

## 0. Escopo e evidência

Este snapshot registra o incremento pedido pelo usuário:

1. O subtítulo da folha (abaixo de *Applications*) deve corresponder ao rótulo do layout atual (Ícones, Cartões, Lista, Configurações).
2. Acrescentar um layout chamado **Settings**.
3. No canto superior direito, os rótulos dos layouts no seletor de modo passam a ser **ícones** em vez de nomes.

Também registra, de forma resumida, as correções de UI validadas pelo usuário no Hyprland entre o STATUS 14 e este snapshot (click-through, toggle de segunda chamada, foco no campo de pesquisa, Esc de primeiro toque, ContentLayer ocupando a área da folha, 100 itens centralizados, barra de pesquisa de linha única).

Toda a evidência de build/teste abaixo foi produzida no ambiente de edição desta sessão. Nada é afirmado sem ter sido executado.

## 1. Arquivos alterados neste incremento

| Arquivo | Mudança |
|---|---|
| `src/ui.rs` | `ViewMode::Settings` + `glyph()` por layout; `settings_view`/`setting_row` (linhas ícone + título + descrição + chip de valor, rolagem própria, bloco centralizado); subtítulo do cabeçalho passa a ler o rótulo do layout ativo de `[ui.mode_switch]`; `mode_switch` passa a desenhar botões só com ícone. |
| `src/config.rs` | `ModeSwitchConfig::label_settings` e `::icon_font_size`; novo `SettingsUiConfig` (17 chaves) em `[ui.settings]`; `default_view` aceita `"settings"`; merge/validação cobrem as chaves novas (configs existentes herdam defaults das chaves ausentes). |
| `config/default.toml` | `label_settings = "Settings"`, `icon_font_size = 18.0`, seção `[ui.settings]` completa; comentário de `default_view` atualizado. |
| `docs/ALI_GLASS_SPEC.md` | Emendada 3.1 → **3.2**: `SettingsPanel` na árvore de `PresentationLayer` (4.5), subtítulo ligada ao layout ativo, seletor só com ícones (7.2), `[ui.mode_switch]`/`[ui.settings]` (11.5), critérios de aceitação (15.6), histórico e resumo normativo. |
| `README.md` | Apresentações atualizadas para quatro layouts + seletor de ícones. |
| `docs/15_PROJECT_STATUS.md` | **NOVO** — este snapshot. |

## 2. Estado de verificação

| Verificação | Resultado |
|---|---|
| `cargo check` | **Passou** — 0 erros, 0 avisos. |
| `cargo test --release` | **Passou** — **28/28** testes (0 falhas). |
| `cargo build --release` | **Passou** — binário `target/release/ali-glass` (~44 MB, ELF), mais novo que todas as fontes. |
| Evidência visual no Hyprland | **Pendente do usuário** — sem sessão Wayland neste ambiente de edição. |

## 3. Comportamento do novo layout Settings

- Quarto botão no seletor (glifo ⚙); ativo mantém a superfície de destaque azul.
- O painel lista entradas de configuração de amostra (Tema, Accent color, Start with Hyprland, Language, About) com ícone, título, descrição e chip de valor — mesma linguagem visual da Lista.
- O modo **não** filtra pela pesquisa e **não** mostra o estado vazio (não é uma lista de aplicativos).
- O subtítulo do cabeçalho mostra o rótulo configurado do layout ativo (`Icons` / `Cards` / `List` / `Settings`), lido de `[ui.mode_switch]`.

## 4. Correções anteriores validadas pelo usuário (resumo)

Registradas aqui por continuidade; todas confirmadas pelo usuário no Hyprland:

- Cliques não atravessam mais para a janela de baixo (input region + layer overlay).
- Segunda chamada do binário fecha a instância ativa (toggle IPC).
- Campo de pesquisa abre com foco.
- `Esc` fecha no primeiro toque, inclusive com texto digitado e foco no campo (`on_key_preview` antes do campo de texto).
- ContentLayer ocupa a área de conteúdo da folha (coluna `w_full`/`h_full`; PresentationLayer com `grow`).
- 100 itens de amostra, blocos de grade/cartões centralizados no espaço disponível.
- Barra de pesquisa de linha única: texto longo rola sob o caret dentro da barra, sem vazar.

## 5. Limitações e problemas conhecidos

- **Sem evidência visual nesta sessão.** A verificação visual do novo layout e do subtítulo cabe ao usuário no Hyprland.
- **Opacidade pós-composição de grupo (`SheetAssemblyGroup`)** continua pendente (reavaliar contra o renderer do Rune — ver STATUS 14 §5).
- Os glifos do seletor usam Unicode coberto por fontes de sistema (▦ ▭ ☰ ⚙); um atlas de ícones dedicado é melhoria futura, não requisito.

## 6. Não iniciado (fases futuras, inalterado)

Descoberta real de `.desktop`, ícones reais, lançamento de aplicativos, pastas/grupos, drag-and-drop, persistência da biblioteca e opacidade pós-composição de grupo.

## 7. Decisões tomadas neste incremento

1. Adicionar **Settings** como quarto renderer de `PresentationLayer` (`SettingsPanel`), não acoplado à pesquisa, em vez de tratá-lo como mais um filtro da biblioteca.
2. O subtítulo passa a ser derivado dos rótulos do seletor (fonte única de rótulos), em vez de texto fixo. A antiga chave `[ui].subtitle` foi marcada como **obsoleta/ignorada** e mantida no schema apenas para que arquivos de configuração existentes continuem a desserializar sem aviso (em vez de cair no fallback de defaults).
3. O seletor de modo exibe ícones; os rótulos textuais configuráveis continuam existindo e alimentam o subtítulo.
4. Emendar a SPEC (3.2) em vez de manter a 3.1 desatualizada (regra de `docs/WHAT.md`).

## 8. Próximas tarefas (ordem de prioridade)

1. **Validar no Hyprland** (usuário): quarto botão ⚙, painel Settings, subtítulo trocando com o layout, ícones do seletor.
2. Reavaliar e implementar **opacidade pós-composição de grupo** contra o renderer do Rune (SPEC 4.10).
3. Produzir **evidência visual headless** (pendência do STATUS 14).
4. Retomar a Fase 2+ (descoberta `.desktop`, ícones, lançamento, pastas).

## 9. Fonte de verdade atual

- Requisitos normativos: `docs/ALI_GLASS_SPEC.md` versão **3.2**.
- Snapshot de implementação mais recente: `docs/15_PROJECT_STATUS.md`.
- Build verde: `cargo check` (0 avisos), `cargo test --release` (28/28), `cargo build --release` (OK).
- Branch de trabalho: `rune-migration`.