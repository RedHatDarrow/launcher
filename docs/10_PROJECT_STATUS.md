# Ali Glass — Project Status 10

> **Data:** 19/12/2026  
> **SPEC correspondente:** `docs/ALI_GLASS_SPEC.md` — versão 3.0  
> **Etapa geral:** Fase 1 — estabilização da base visual e da arquitetura de composição.  
> **Estado desta etapa:** arquitetura de camadas 3.0 aprovada e especificada; implementação ainda pendente. O código-fonte permanece na arquitetura de composição descrita pelo STATUS 09 / SPEC 2.1.

---

## 0. Como usar este documento

Este snapshot registra a mudança de requisitos da SPEC 2.1 para a SPEC 3.0. Ele não afirma que a arquitetura 3.0 já esteja implementada.

A SPEC define o destino; este STATUS registra o estado real conhecido. Antes de editar o checkout, conferir `git status`, `git diff` e os arquivos atuais. Não presumir que o pacote usado para esta atualização seja idêntico ao checkout local mais recente.

## 1. Mudança aprovada

A composição visual deixa de ser descrita como duas camadas acopladas por bounds e passa a ser uma arquitetura hierárquica, extensível e ordenada de camadas e grupos.

A hierarquia aprovada é:

```text
SceneRoot
├── BackdropLayer
├── SheetAssemblyGroup
│   ├── SheetSurfaceLayer
│   └── ContentLayer
│       ├── HeaderLayer
│       │   ├── Title
│       │   ├── Subtitle / AuxiliaryText
│       │   ├── Search
│       │   └── ViewModeSwitch
│       └── PresentationLayer
│           ├── IconGrid
│           ├── CardGrid
│           └── ListView
├── FolderOverlayGroup
└── GlobalOverlayRoot
    ├── ContextMenuLayer
    ├── DragPreviewLayer
    ├── TooltipLayer
    ├── DialogLayer
    └── NotificationLayer
```

Pontos aprovados:

- `BackdropLayer` cobre toda a saída, inclusive a região ocupada futuramente pela folha; não consulta nem exclui os bounds da folha.
- `SheetSurfaceLayer` e `ContentLayer` são camadas lógicas distintas dentro de `SheetAssemblyGroup`.
- `HeaderLayer`, incluindo o título, é separado dos renderers Ícones, Cartões e Lista.
- `PresentationLayer` ativa somente um renderer por vez, sem duplicar ou alterar a biblioteca subjacente.
- `FolderOverlayGroup` aparece acima da folha/conteúdo, com propriedades e animações próprias, ancorado à geometria da folha sem herdar automaticamente a opacidade de entrada dela.
- A arquitetura aceita overlays futuros, sem exigir que sejam implementados nesta etapa.
- Animações são trilhas aplicadas às camadas, componentes e grupos; não são camadas visuais. Devem existir animações independentes e animações de grupo/filhos.
- Camada lógica não implica textura GPU dedicada. Alvos offscreen são usados quando efeitos de grupo, especialmente opacidade pós-composição, exigirem isolamento correto.

## 2. Mudança da composição GPU

A estratégia especificada na versão 2.1 fica substituída.

**Estratégia antiga, agora não permitida:** `Backdrop` desenhado em quatro regiões ao redor dos bounds da folha e operação de blending de destino que multiplica os pixels já existentes dentro desses bounds.

**Estratégia requerida pela SPEC 3.0:**

1. desenhar o backdrop fullscreen sobre toda a saída;
2. desenhar superfície e conteúdo da folha em um alvo transparente isolado quando for necessário aplicar opacidade de grupo;
3. aplicar a opacidade uma única vez ao resultado já composto do grupo;
4. compor esse resultado sobre o backdrop;
5. desenhar pastas e overlays superiores segundo z-order explícito.

O alvo isolado da folha não pode conter pixels do backdrop, deve incluir as expansões de sombra/efeitos e deve ser reutilizado. Não pode haver readback de pixels para CPU nem alocação de textura por frame. O blending deve manter consistência de alpha premultiplicado.

## 3. Valores e comportamento preservados

A SPEC 3.0 preserva os requisitos anteriores que não foram substituídos, incluindo:

| Parâmetro | Valor padrão |
|---|---:|
| Backdrop | `#000000`, opacidade `0.01` |
| Folha | `#e4e7eC`, opacidade `0.95` |
| Fade do backdrop | `750 ms` |
| Atraso da folha | `250 ms` |
| Crescimento da folha | `500 ms` |
| Escala inicial | `0.85` |
| Início do assentamento | `0.95` |
| Deslocamento inicial | `25%` da altura final |

Os tempos continuam configuráveis. Portanto, a configuração experimental `backdrop_fade_ms = 250`, `sheet_delay_ms = 250` e `sheet_growth_ms = 500` continua válida: o backdrop completa seu fade fullscreen antes de a entrada da folha começar.

## 4. Estado do código no pacote de referência

Nenhuma alteração de código Rust, `config/default.toml`, `Cargo.toml` ou `Cargo.lock` foi feita ao aprovar a SPEC 3.0.

O código inspecionado ainda corresponde ao desenho anterior:

- `src/scene.rs` calcula os bounds da folha e divide o backdrop em quatro regiões que excluem essa área;
- `src/opacity.rs` implementa uma primitiva que usa blending de destino para multiplicar os pixels já renderizados;
- `src/main.rs` compõe backdrop, superfície, widgets e a primitiva de opacidade na mesma superfície/render pass;
- ainda não existe uma árvore explícita de `SceneRoot`, `SheetAssemblyGroup`, `ContentLayer`, `FolderOverlayGroup` e `GlobalOverlayRoot`.

Consequentemente, a implementação atual **não está alinhada à SPEC 3.0**. A SPEC 3.0 é o novo requisito normativo; a migração do código é o próximo trabalho.

## 5. Validação de compilação reportada pelo usuário

O usuário executou `cargo check`, `cargo test` e `cargo build --release` no checkout local. Os três comandos foram bloqueados pelo mesmo erro de compilação em `src/opacity.rs`:

```text
error[E0560]: struct `iced::wgpu::RenderPipelineDescriptor<'_>`
has no field named `multiview_mask`

available fields are: `multiview`
```

Também foi reportado o warning de import não utilizado `self` em `widget::shader::{self, ...}`.

Correção localizada indicada pelo próprio compilador, ainda não registrada como aplicada neste snapshot:

- remover `self` do import de `widget::shader`;
- substituir `multiview_mask: None` por `multiview: None`.

Como os três comandos falharam na compilação do binário, os testes e o build release não chegaram a validar o runtime. `cargo fmt --check` ainda não foi reportado. Nesta atualização documental, não foram executados comandos Cargo.

## 6. Próxima implementação

A próxima etapa deve implementar a arquitetura 3.0 em passos pequenos, mantendo a SPEC como contrato:

1. resolver o erro de compatibilidade `multiview_mask`/`multiview` e remover o import não utilizado, para recuperar a compilação de base;
2. definir a representação da árvore de camadas, grupos, propriedades comuns, coordenadas e z-order explícito;
3. separar `BackdropLayer`, `SheetSurfaceLayer` e `ContentLayer` sem mudar ainda os detalhes visuais aprovados;
4. implementar um alvo GPU transparente reutilizável para a composição isolada de `SheetAssemblyGroup`;
5. compor o grupo da folha sobre o backdrop fullscreen, removendo a exclusão dos bounds da folha e o multiplicador de framebuffer de destino;
6. separar `HeaderLayer` e `PresentationLayer`, preservando os três modos e o conteúdo atual de demonstração;
7. criar a estrutura de `FolderOverlayGroup` e do ponto de extensão de overlays, mesmo que a funcionalidade interativa das pastas venha depois;
8. implementar herança de transformações/opacidade, trilhas locais e de grupo e hit-testing coerente com z-order;
9. adicionar testes unitários e de integração/aceitação para ordem, alpha, bounds, animações independentes e comportamento visual no Hyprland;
10. atualizar este STATUS com evidências reais ao concluir cada marco relevante, criando `11_PROJECT_STATUS.md` quando o próximo snapshot significativo for necessário.

Não implementar todos os overlays futuros nesta fase. A prioridade é provar a composição correta do backdrop e da folha com uma arquitetura que permita acrescentar as demais camadas sem refazer o núcleo.

## 7. Arquivos documentais desta etapa

| Arquivo | Estado | Conteúdo |
|---|---|---|
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Nova versão normativa 3.0; arquitetura de camadas, animações independentes, composição GPU e critérios atualizados. |
| `docs/10_PROJECT_STATUS.md` | **NOVO** | Registro da aprovação da SPEC 3.0 e da divergência atual entre requisito e implementação. |

Os snapshots `01` a `09` foram preservados sem alterações.

---

## 8. Continuidade documental

- `docs/ALI_GLASS_SPEC.md` — fonte normativa atual: versão 3.0.
- Este é o snapshot mais recente: `docs/10_PROJECT_STATUS.md`.
- O código ainda precisa ser migrado da composição descrita no STATUS 09 para a árvore de camadas da SPEC 3.0.
- O próximo snapshot será `11_PROJECT_STATUS.md`, criado somente após o próximo marco relevante e preservando este registro.
