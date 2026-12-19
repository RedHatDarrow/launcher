# Ali Glass — Status do Projeto 04

> **Tipo de documento:** snapshot numerado do estado de implementação  
> **Arquivo:** `docs/04_PROJECT_STATUS.md`  
> **Data do snapshot:** 19/12/2026  
> **Projeto / crate:** `ali-glass`  
> **Etapa geral:** Fase 1 — estabilização da base visual, configuração, instância única, curvas e identidade visual  
> **Estado desta etapa:** novos valores padrão de paleta preparados em `config/default.toml`; compilação e conferência visual no Hyprland ainda não realizadas.

---

## 0. Como usar este documento

Este é o snapshot mais recente do estado conhecido. Ele complementa `docs/ALI_GLASS_SPEC.md` e os snapshots anteriores; não os substitui. A SPEC define o produto pretendido. Este STATUS registra o ponto atual do desenvolvimento e as evidências disponíveis.

Antes de continuar, a próxima IA DEVE conferir o checkout real com `git status`, `git diff` e leitura dos arquivos envolvidos. Não presumir que todos os patches anteriores estão aplicados só porque aparecem nos snapshots.

## 1. Resumo desta atualização

A paleta padrão do Ali Glass foi alterada para uma aparência escura, inspirada na superfície Apps do macOS e no efeito glass do Cutefish. A mudança nesta etapa é de configuração e documentação; não houve alteração no código Rust nem na lógica de renderização.

Não foram encontrados valores fixos oficiais de RGBA publicados para o painel Apps do macOS ou para o efeito glass do Cutefish. A Apple descreve materiais semânticos e adaptativos; o Cutefish documenta blur no compositor, tint na superfície cliente e um controle de intensidade do glass. Os números abaixo são, portanto, aproximações estáticas escolhidas para o Ali Glass, e não valores oficiais extraídos dos projetos.

Referências consultadas:
- [Apple — NSVisualEffectView](https://developer.apple.com/documentation/appkit/nsvisualeffectview)
- [Apple — Human Interface Guidelines: Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
- [Cutefish — Architecture](https://cutefish.org/docs/architecture/)
- [Cutefish — novidades de novembro de 2026](https://cutefish.org/blog/whats-new-november-2026/)

## 2. Valores de paleta definidos

| Elemento | Cor | Opacidade |
|---|---|---:|
| Backdrop fullscreen | `#000000` | `0.40` |
| Folha principal | `#0B1B33` | `0.78` |
| Borda da folha | `#D8E5F7` | `0.18` |
| Brilho superior | `#FFFFFF` | `0.12` |
| Texto primário | `#F5F7FA` | `1.0` |
| Texto secundário | `#AAB6C8` | `1.0` |
| Campo de pesquisa | `#FFFFFF` | `0.08` |
| Borda de pesquisa | `#D8E5F7` | `0.15` |
| Seleção | `#0A84FF` | `0.42` |
| Modo ativo | `#0A84FF` | `0.72` |
| Modo inativo | `#FFFFFF` | `0.08` |
| Hover | `#FFFFFF` | `0.14` |
| Cartões e linhas | `#FFFFFF` | `0.08` |
| Bordas de cartões/linhas | `#D8E5F7` | `0.12` |

A paleta assume modo escuro. O azul `#0A84FF` é usado como cor de destaque/seleção. Os parâmetros continuam configuráveis por TOML.

## 3. Arquivos desta atualização

| Arquivo | Estado | Alteração |
|---|---|---|
| `config/default.toml` | **MODIFICADO** | Atualiza somente cores e opacidades padrão; acrescenta comentário que identifica os valores como aproximações estáticas. |
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Incrementa a versão para 1.5; atualiza as tabelas normativas de cores e documenta a distinção entre materiais nativos e paleta fixa. |
| `docs/04_PROJECT_STATUS.md` | **NOVO** | Registra esta atualização e seu estado de validação. |

Nenhum arquivo Rust foi modificado. Não foram alterados parâmetros de geometria, animação, easing, Layer Shell ou instância única.

## 4. Observações sobre o efeito visual

- O macOS utiliza materiais semânticos com translucidez, blur e vibrancy. Uma combinação hexadecimal + alpha não consegue reproduzir integralmente esse comportamento.
- O Cutefish documenta um modelo em que o compositor desfoca o conteúdo atrás da superfície e a superfície aplica seu próprio tint. O valor de tint é ajustável, mas não foi encontrada uma tabela pública de RGBA padrão.
- Esta mudança configura cores/alpha. Ela **não implementa blur** e não garante que o Hyprland esteja aplicando blur à camada do Ali Glass. A aparência final depende também da política de blur do compositor e do wallpaper.
- A paleta foi escolhida visualmente como aproximação de um painel escuro azul-marinho, com superfícies internas brancas translúcidas e destaque azul.

## 5. Comportamento de configuração existente

O código conhecido carrega `config/default.toml` por `include_str!`, e mistura os defaults embarcados com os valores explicitamente presentes no arquivo do usuário. Portanto:

1. A mudança do default exige recompilar o Ali Glass para incorporar o novo `config/default.toml`.
2. Um arquivo já existente em `~/.config/ali-glass/config.toml` (ou em `$XDG_CONFIG_HOME/ali-glass/config.toml`) que contenha valores explícitos antigos continuará prevalecendo sobre os novos defaults.
3. Para experimentar a nova paleta, o usuário deve atualizar manualmente os campos de cor/opacidade correspondentes no arquivo pessoal, preservando as outras preferências. Não apagar nem sobrescrever o arquivo pessoal automaticamente.

## 6. Validação desta etapa

- [x] Valores hexadecimais no formato `#RRGGBB`.
- [x] TOML parseado com `tomllib` (Python) sem erro.
- [x] Cores e opacidades conferidas contra as estruturas já existentes de configuração.
- [ ] `cargo check` executado no checkout real.
- [ ] `cargo test` executado no checkout real.
- [ ] Compilação `cargo build --release` após atualização do default embarcado.
- [ ] Teste visual no Hyprland, com wallpaper claro e escuro.
- [ ] Avaliação de legibilidade e contraste em ícones, cartões, lista e pesquisa.

Não foi executado `cargo check`, `cargo test` ou teste visual nesta sessão. Não marcar a paleta como validada até o usuário conferir o resultado real.

## 7. Próximas ações

1. Aplicar o ZIP desta entrega e verificar `git diff`.
2. Atualizar o arquivo de configuração pessoal com os novos valores, sem descartar outras preferências.
3. Executar `cargo check`, `cargo test` e `cargo build --release`.
4. Abrir o Ali Glass no Hyprland e avaliar a paleta em cima do wallpaper real.
5. Se necessário, ajustar os números do TOML em uma alteração posterior, sem tocar no código Rust.
6. Confirmar se o blur da camada está configurado no Hyprland; a paleta não substitui esse efeito.

---

## 8. Continuidade documental

- `docs/ALI_GLASS_SPEC.md` é a especificação completa e normativa do produto.
- Este arquivo é o snapshot atual do estado de implementação.
- O próximo snapshot, após uma etapa significativa, será `docs/05_PROJECT_STATUS.md`.
- Preservar os snapshots anteriores.
- Manter a entrega em um único ZIP com somente arquivos novos/modificados e caminhos relativos preservados.
