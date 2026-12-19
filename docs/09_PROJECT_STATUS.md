# Ali Glass — Project Status 09

> **Data:** 19/12/2026  
> **SPEC correspondente:** `docs/ALI_GLASS_SPEC.md` — versão 2.1  
> **Etapa geral:** Fase 1 — estabilização da base visual e da arquitetura de animação.  
> **Estado desta etapa:** opacidade da folha reorganizada para uma operação única de blending GPU, cobrindo superfície, conteúdo e sombras; backdrop e SheetSurface agora são componentes de cena separados.

---

## 0. Como usar este documento

Este snapshot complementa `docs/ALI_GLASS_SPEC.md` e os status anteriores. A SPEC define o produto pretendido; este documento registra o estado conhecido desta atualização.

Antes de continuar, a próxima IA DEVE conferir o checkout real com `git status`, `git diff` e leitura dos arquivos envolvidos. Não presumir que todos os patches anteriores estão aplicados apenas porque aparecem nos snapshots.

## 1. Problema que motivou a alteração

O usuário observou que, sobre aplicativos de fundo claro, a folha parecia mudar de opacidade de forma descontínua durante a abertura. A implementação anterior desenhava a superfície da folha na cena e aplicava opacidade separadamente aos elementos internos. A superfície base não participava da mesma progressão dos widgets, e os alphas independentes não representavam uma única composição de grupo.

O objetivo desta etapa foi fazer com que a folha inteira surgisse continuamente, usando a mesma curva Bézier da escala, sem fade individual dos widgets e sem modificar a opacidade final configurada em `[sheet].opacity`.

## 2. Arquitetura implementada

### 2.1 Progresso de opacidade

`src/animation.rs` expõe `AnimationProgress.sheet_opacity`. Esse valor é derivado do mesmo progresso já calculado pela curva `sheet_scale` e limitado a `0.0..=1.0`.

Consequências:

- antes do início da folha, a opacidade do grupo é zero;
- durante o crescimento, escala e opacidade avançam com a mesma curva;
- ao final, o multiplicador chega a um;
- o valor `[sheet].opacity` permanece sendo a opacidade visual final da superfície, atualmente `0.95`.

### 2.2 Composição GPU

Foi criado `src/opacity.rs`, que implementa um widget Shader/Primitive do Iced usando o renderer `wgpu` já existente.

O desenho GPU final usa uma operação de blend com contribuição da fonte igual a zero e fator de destino `SrcAlpha`. O shader fornece o progresso da folha como alpha; com isso, os canais RGBA já renderizados dentro dos bounds do grupo são multiplicados por esse único valor, no render pass já aberto pelo Iced. A API `Primitive::draw` permite executar no render pass existente, e o retângulo de recorte do primitive limita a operação aos bounds do grupo.

A implementação:

- não adiciona dependências;
- não lê pixels de volta para a CPU;
- não aloca uma textura offscreen por frame;
- atualiza apenas um uniform de 16 bytes durante a animação;
- deixa de inserir o shader quando a opacidade chega a `1.0`.

Este mecanismo é uma operação de blending de destino executada no render pass existente do framebuffer Iced/Wayland. Não é uma textura offscreen separada nem uma segunda superfície Wayland.

### 2.3 Limites do grupo e backdrop

`src/scene.rs` calcula a extensão necessária para cobrir todas as sombras configuradas: expansão lateral, superior e inferior. `src/geometry.rs` atualiza os fixtures dos testes para refletir o novo campo `sheet_opacity` em `AnimationProgress`.

`Backdrop` desenha exclusivamente o fundo em quatro regiões ao redor dos bounds reservados para a folha e suas sombras. A região interna não recebe o alpha do backdrop, impedindo que a operação de multiplicação da folha altere a animação independente do fundo. Como consequência visual, o overlay de 1% do backdrop não é aplicado no retângulo da folha e das sombras durante a abertura; essa diferença é intencional para preservar a composição do grupo.

`SheetSurface` é um Canvas separado, colocado como camada base dentro do grupo da folha. Ele desenha a superfície, borda, brilho e sombras. Em seguida, `main.rs` desenha os widgets e coloca o shader como último elemento visual. Assim, o desenho de multiplicação recebe somente pixels da folha e do conteúdo, não os pixels do backdrop.

`opaque()` continua sendo usado para captura de eventos do mouse, não para opacidade visual.

### 2.4 Widgets internos

`src/main.rs` passa `1.0` a `app_content()`. Textos, ícones, pesquisa, controles e demais widgets mantêm seus alphas normais. O fade da folha é aplicado depois, no desenho GPU de multiplicação do destino.

A chave antiga `content_follows_sheet_opacity` permanece aceita apenas por compatibilidade com TOMLs pessoais antigos, através do campo legado em `src/config.rs`; ela não controla mais o comportamento e não aparece no template padrão.

## 3. Arquivos modificados ou adicionados

| Arquivo | Estado | Alteração |
|---|---|---|
| `config/default.toml` | **MODIFICADO** | Remove a opção obsoleta `content_follows_sheet_opacity`; os demais valores padrão permanecem inalterados. |
| `src/animation.rs` | **MODIFICADO** | Expõe `sheet_opacity`, igual ao progresso de `sheet_scale` limitado a `0.0..=1.0`; adiciona teste intermediário. |
| `src/config.rs` | **MODIFICADO** | Mantém compatibilidade de leitura com `content_follows_sheet_opacity` em configurações pessoais antigas, ignorando seu valor. |
| `src/geometry.rs` | **MODIFICADO** | Atualiza os valores de `AnimationProgress` usados pelos testes para incluir a opacidade da folha. |
| `src/main.rs` | **MODIFICADO** | Posiciona `SheetSurface`, widgets e desenho de multiplicação dentro dos bounds do grupo, nesta ordem. |
| `src/opacity.rs` | **NOVO** | Implementa o widget Shader/Primitive wgpu que multiplica RGBA do destino pelo progresso de opacidade da folha. |
| `src/scene.rs` | **MODIFICADO** | Separa o desenho do backdrop (`Backdrop`) da superfície da folha (`SheetSurface`), calcula extensões de sombra e mantém teste dos bounds. |
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Atualiza a SPEC para 2.1 e define a separação entre backdrop e superfície da folha dentro da composição de opacidade única. |
| `docs/09_PROJECT_STATUS.md` | **NOVO** | Registra esta etapa e suas validações pendentes. |

`Cargo.toml`, `Cargo.lock` e configurações pessoais não foram alterados.

## 4. Configuração preservada

Os valores aprovados permanecem inalterados:

| Parâmetro | Valor |
|---|---:|
| Backdrop | `#000000` |
| Opacidade do backdrop | `0.01` |
| Folha | `#e4e7eC` |
| Opacidade final da folha | `0.95` |
| Fade do backdrop | `750 ms` |
| Atraso da folha | `250 ms` |
| Crescimento da folha | `500 ms` |
| Escala inicial | `0.85` |
| Início do assentamento | `0.95` |
| Deslocamento inicial | `25.0%` |

As três curvas Bézier configuradas permanecem intactas. A opacidade da folha usa a curva `sheet_scale`; não foi adicionado um parâmetro ou uma curva de fade da folha independente.

## 5. Validação

Testes adicionados no código:

- `sheet_opacity_uses_the_sheet_scale_curve_continuously`: verifica que a opacidade intermediária corresponde ao progresso da curva de escala e permanece entre zero e um;
- `animation_curves_reach_their_final_positions`: continua verificando o endpoint final da opacidade;
- `opacity_group_extents_cover_configured_shadows`: verifica os limites calculados para as sombras padrão.

Validação executada nesta sessão:

- [x] Inspeção da implementação Iced 0.14: `Stack` desenha elementos em ordem e `with_layer` restringe o desenho por bounds; não representa, por si só, uma textura offscreen de grupo.
- [x] Revisão estática da ordem de desenho: backdrop fora do grupo; dentro dele, SheetSurface, widgets e, por último, desenho de multiplicação de opacidade.
- [x] Revisão estática dos bounds do grupo para incluir sombras.
- [x] Revisão estática dos valores de animação, sem alteração do TOML.
- [ ] `cargo fmt --check`.
- [ ] `cargo check`.
- [ ] `cargo test`.
- [ ] `cargo build --release`.
- [ ] Testar visualmente sobre aplicações claras e escuras no Hyprland.
- [ ] Confirmar que não existe salto de opacidade no início ou no final da animação.
- [ ] Confirmar que as sombras acompanham o mesmo fade sem duplicação de alpha.

Nenhuma compilação Rust ou execução visual foi realizada nesta sessão; o ambiente de trabalho não possui `cargo`/`rustc`. Portanto, esta alteração está implementada no código-fonte entregue, mas ainda não foi validada em runtime.

## 6. Próximos passos

1. Aplicar o ZIP na raiz do repositório e revisar `git diff`.
2. Executar `cargo fmt --check`, `cargo check`, `cargo test` e `cargo build --release`.
3. Abrir o Ali Glass sobre uma aplicação predominantemente branca e observar a animação inteira.
4. Repetir sobre um fundo escuro e sobre o desktop.
5. Conferir principalmente: início em transparência zero, evolução contínua com `sheet_scale`, opacidade final correspondente a `[sheet].opacity = 0.95`, sombras sincronizadas e backdrop independente.
6. Se houver erro de compilação ou artefato visual, corrigir de forma localizada e criar o próximo snapshot numerado `10_PROJECT_STATUS.md` quando a etapa for concluída.

---

## 7. Continuidade documental

- `docs/ALI_GLASS_SPEC.md` é a especificação completa e normativa.
- Este é o snapshot mais recente: `docs/09_PROJECT_STATUS.md`.
- O próximo snapshot relevante será `docs/10_PROJECT_STATUS.md`.
- Preservar os snapshots anteriores.
- Toda entrega deve ser um único ZIP com somente arquivos novos/modificados e caminhos relativos preservados.
