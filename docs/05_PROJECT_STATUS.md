# Ali Glass — Project Status 05

> **Data:** 19/12/2026  
> **SPEC correspondente:** `docs/ALI_GLASS_SPEC.md` — versão 1.6  
> **Etapa geral:** Fase 1 — estabilização da base visual, configuração, instância única, curvas e identidade visual.  
> **Estado desta etapa:** paleta padrão alterada de folha escura para vidro branco fosco; compilação e conferência visual ainda pendentes.

---

## 0. Como usar este documento

Este é o snapshot cronológico mais recente do estado conhecido. Ele complementa `docs/ALI_GLASS_SPEC.md` e os snapshots anteriores; não os substitui. A SPEC define o produto pretendido. Este STATUS registra o ponto atual do desenvolvimento e as evidências disponíveis.

Antes de continuar, a próxima IA DEVE conferir o checkout real com `git status`, `git diff` e leitura dos arquivos envolvidos. Não presumir que todos os patches anteriores estão aplicados apenas porque aparecem nos snapshots.

## 1. Resumo desta atualização

O usuário não gostou da folha preta/azul-marinho da paleta anterior e pediu uma superfície branca, com aparência de vidro. A folha padrão agora usa um branco frio translúcido, textos escuros e controles internos com diferenças sutis de luminosidade. O backdrop escuro permanece para separar o launcher do desktop.

A alteração é limitada à configuração padrão e à documentação. Nenhum arquivo Rust ou comportamento de renderização foi alterado.

Os valores são uma aproximação visual própria do Ali Glass, não valores oficiais publicados pela Apple ou pelo Cutefish. A aparência final depende da composição alpha e da disponibilidade/configuração de blur no compositor.

## 2. Paleta padrão atual

| Elemento | Cor | Opacidade |
|---|---|---:|
| Backdrop | `#000000` | `0.40` |
| Folha | `#F4F7FC` | `0.62` |
| Borda da folha | `#FFFFFF` | `0.58` |
| Brilho superior | `#FFFFFF` | `0.42` |
| Texto primário | `#172338` | `1.0` |
| Texto secundário | `#56657A` | `1.0` |
| Pesquisa | `#FFFFFF` | `0.38` |
| Borda da pesquisa | `#FFFFFF` | `0.78` |
| Seleção da pesquisa | `#0A84FF` | `0.42` |
| Modo ativo | `#0A84FF` | `0.72` |
| Modo inativo | `#25364E` | `0.06` |
| Modo hover | `#25364E` | `0.11` |
| Superfícies de cartões/lista | `#FFFFFF` | `0.30` |
| Bordas de cartões/lista | `#FFFFFF` | `0.72` |

A folha está deliberadamente translucida: `opacity = 0.62` preserva uma parcela visível do fundo. Os textos mudaram de claros para escuros para manter contraste sobre a superfície branca.

## 3. Arquivos desta atualização

| Arquivo | Estado | Alteração |
|---|---|---|
| `config/default.toml` | **MODIFICADO** | Substitui a paleta escura por defaults de vidro branco e ajusta pesquisa, controles, ícones, cartões e lista. |
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Incrementa a SPEC para 1.6 e atualiza os requisitos/defaults da paleta. |
| `docs/05_PROJECT_STATUS.md` | **NOVO** | Registra esta etapa e suas validações pendentes. |

Nenhum arquivo Rust foi alterado. Geometria, dimensões, Layer Shell, animações, easing e instância única permanecem inalterados.

## 4. Configuração pessoal existente

O programa incorpora `config/default.toml` na compilação e mescla seus defaults com a configuração pessoal. Valores explicitamente definidos pelo usuário continuam prevalecendo.

Portanto, se `~/.config/ali-glass/config.toml` (ou `$XDG_CONFIG_HOME/ali-glass/config.toml`) já existir, alterar apenas `config/default.toml` não substitui os valores de folha/texto existentes. Para testar a nova aparência, atualizar nesse arquivo pessoal os campos de paleta correspondentes, preservando as demais configurações. Não apagar nem sobrescrever o TOML pessoal automaticamente.

## 5. Validação desta etapa

- [x] `config/default.toml` parseado com `tomllib` sem erro.
- [x] Valores de cor/opacidade conferidos contra as seções existentes.
- [x] SPEC incrementada para versão 1.6.
- [ ] `cargo check` após aplicação no checkout real.
- [ ] `cargo test` após aplicação no checkout real.
- [ ] `cargo build --release` após incorporação dos novos defaults.
- [ ] Inspeção visual no Hyprland sobre wallpapers claros e escuros.
- [ ] Verificação de contraste em pesquisa, modos, ícones, cartões e lista.
- [ ] Confirmar que o blur do compositor está habilitado/configurado se o efeito de vidro precisar de mais profundidade.

Não foi executado `cargo check`, `cargo test`, `cargo build --release` nem teste visual nesta sessão. Não marcar a paleta como validada até o usuário testar o resultado real.

## 6. Próximas ações

1. Aplicar o ZIP desta entrega e revisar `git diff`.
2. Atualizar os campos de paleta no TOML pessoal, se ele já existir.
3. Executar `cargo check`, `cargo test` e `cargo build --release`.
4. Avaliar a aparência no Hyprland em cima de wallpapers claros e escuros.
5. Ajustar apenas valores TOML em uma próxima etapa, se necessário; evitar alterações no código Rust para ajustes puramente cromáticos.

---

## 7. Continuidade documental

- `docs/ALI_GLASS_SPEC.md` é a especificação completa e normativa do produto.
- Este arquivo é o snapshot atual do estado de implementação.
- O próximo snapshot, após uma etapa significativa, será `docs/06_PROJECT_STATUS.md`.
- Preservar os snapshots anteriores.
- A entrega deve continuar sendo um único ZIP, contendo apenas arquivos novos/modificados e caminhos relativos preservados.
