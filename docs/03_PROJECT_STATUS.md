# Ali Glass — Status do Projeto 03

> **Tipo de documento:** snapshot numerado do estado de implementação  
> **Arquivo:** `docs/03_PROJECT_STATUS.md`  
> **Data do snapshot:** 19/12/2026  
> **Projeto / crate:** `ali-glass`  
> **Versão declarada no Cargo.toml:** `0.1.0`  
> **Etapa geral:** Fase 1 — estabilização da base visual, configuração, instância única e curvas de animação configuráveis  
> **Estado de validação:** implementação de curvas Bézier preparada; ainda precisa ser aplicada ao working tree e validada com `cargo check`, `cargo test` e execução no Hyprland.

---

## 0. Como usar este documento

Este arquivo é o snapshot mais recente do estado conhecido do projeto. Ele complementa, mas não substitui, `docs/ALI_GLASS_SPEC.md`.

Uma IA que assumir o projeto DEVE ler:

1. `docs/ALI_GLASS_SPEC.md` — requisitos normativos e decisões aprovadas.
2. Este arquivo, por possuir o maior prefixo numérico — estado atual, implementação, validação e próximas tarefas.

Os snapshots `01_PROJECT_STATUS.md` e `02_PROJECT_STATUS.md` são históricos e NÃO DEVEM ser sobrescritos.

### 0.1 Legenda

- **IMPLEMENTADO NO PATCH:** código preparado no patch, mas ainda não confirmado no repositório do usuário.
- **IMPLEMENTADO NO CÓDIGO:** implementação identificada nos arquivos de origem considerados.
- **PARCIAL:** parte do comportamento existe, mas não corresponde à funcionalidade final.
- **PENDENTE DE VALIDAÇÃO:** falta confirmação de compilação, testes ou runtime.
- **NÃO INICIADO:** ainda não implementado.
- **VALIDADO:** há evidência concreta fornecida pelo usuário ou teste executado no ambiente disponível.

### 0.2 Proveniência

Este snapshot foi elaborado sobre os arquivos-fonte exportados nas entregas anteriores (`ali-glass-config-integration-patch.zip` e `ali-glass-latest-modifications.zip`) e sobre o snapshot `02_PROJECT_STATUS.md`. A sessão não acessa diretamente o working tree em `/home/pessoal/github/dev/launcher`. Antes de aplicar, a próxima IA DEVE conferir `git status`, `git diff` e o conteúdo real dos arquivos.

Não foi possível executar `cargo check` ou `cargo test` nesta sessão. Este snapshot descreve o patch produzido, não uma compilação aprovada.

---

# 1. Resumo executivo

O Ali Glass permanece na Fase 1. A nova alteração substitui a seleção de easing por nomes fixos por uma implementação genérica de curvas Bézier cúbicas, configurável independentemente para três propriedades animadas: fade do fundo, escala da folha e posição vertical da folha.

Cada curva é definida em `config/default.toml` como uma lista de quatro valores `[x1, y1, x2, y2]`. O mecanismo calcula o parâmetro `t` por busca binária sobre a componente X e então avalia Y. Não adiciona dependências Cargo.

A curva de escala e a curva de posição são separadas: a escala controla o crescimento da folha; a posição controla o assentamento durante o trecho final entre a escala configurada (95% por padrão) e o centro. A curva do fundo controla somente a opacidade do backdrop.

**Estado:** patch preparado; não afirmar compilação nem execução funcional até o usuário aplicar e validar.

## 1.1 Próximas ações imediatas

1. Aplicar o ZIP contendo somente os arquivos alterados/novos.
2. Inspecionar `git diff --stat` e `git diff` para verificar que não há alterações fora do escopo.
3. Executar `cargo fmt --check` (não formatar arquivos não relacionados).
4. Executar `cargo check`.
5. Executar `cargo test`.
6. Testar visualmente os três canais de animação no Hyprland.
7. Só então marcar a curva genérica como VALIDADA.

---

# 2. Estado em relação à SPEC

| Requisito | Estado | Evidência / observação |
|---|---|---|
| Função genérica de cubic Bézier | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Novo `src/easing.rs`; resolve o componente X por 20 iterações de busca binária e avalia Y. |
| Curvas independentes por propriedade animada | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | `backdrop_fade`, `sheet_scale` e `sheet_position` em `[animation.curves]`. |
| Curvas editáveis via TOML | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Arrays de quatro floats em `config/default.toml`; sem nomes de easing predefinidos obrigatórios. |
| Curva com overshoot | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Y1/Y2 aceitam `-2.0..=2.0`; X1/X2 exigem `0.0..=1.0`. |
| Easing do backdrop | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Curva independente; resultado limitado a `0..=1` porque controla opacidade. |
| Easing da escala | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Curva independente; valores acima de 1 permitem leve overshoot de escala. Valores negativos são limitados a zero na geometria para não reduzir a folha abaixo da escala inicial. |
| Easing do deslocamento | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Curva separada aplicada ao progresso de assentamento entre 95% e 100%. |
| Cálculo no ciclo de animação sem leitura do arquivo | **IMPLEMENTADO NO PATCH** | Curvas já desserializadas em estruturas Rust; `sample()` opera sobre arrays em memória e não faz I/O nem alocações. |
| Preservação de config antiga com `animation.easing` | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Campo legado opcional é aceito durante desserialização para evitar falha em arquivos antigos; os arrays novos vêm dos defaults mesclados e prevalecem. |
| Layer Shell / fallback | **IMPLEMENTADO NO CÓDIGO / PENDENTE DE VALIDAÇÃO** | Status anterior preservado; sem nova validação nesta etapa. |
| Instância única toggle | **IMPLEMENTADO NO PATCH / PENDENTE DE VALIDAÇÃO** | Status anterior preservado; sem nova validação nesta etapa. |
| Biblioteca real de aplicativos | **NÃO INICIADO** | `.desktop`, ícones reais, lançamento, pastas e persistência continuam pendentes. |

---

# 3. Modelo de curvas

## 3.1 Formato TOML

```toml
[animation.curves]
backdrop_fade = [0.215, 0.61, 0.355, 1.0]
sheet_scale = [0.85, 0.09, 0.15, 0.91]
sheet_position = [0.85, 0.09, 0.15, 0.91]
```

A ordem é sempre `[x1, y1, x2, y2]`, idêntica à função CSS `cubic-bezier(x1, y1, x2, y2)`.

Editor sugerido e documentado também como comentário no TOML: https://easingwizard.com/.

## 3.2 Validação

- Os quatro valores devem ser finitos.
- `x1` e `x2` devem estar no intervalo inclusivo `0.0..=1.0`, mantendo a curva de tempo invertível.
- `y1` e `y2` podem sair de `0.0..=1.0` para criar overshoot, mas ficam limitados a `-2.0..=2.0` por segurança de geometria/opacidade.
- A função retorna exatamente 0 para progresso 0 e exatamente 1 para progresso 1.
- A entrada `x` é limitada a `0.0..=1.0`.

## 3.3 Cálculo

A curva usa os pontos extremos P0=(0,0), P3=(1,1) e os controles P1=(x1,y1), P2=(x2,y2). Para obter Y a partir do progresso temporal X, o código procura o `t` cuja componente X mais se aproxima da entrada, usando 20 iterações de bisseção; depois calcula a componente Y nesse `t`.

O custo é fixo e pequeno: 20 passos por amostragem, sem I/O, alocação de heap ou parsing no frame loop. Não foi feito benchmark; a classificação de custo reduzido é uma avaliação algorítmica, não uma medição.

## 3.4 Aplicação às animações

- `backdrop_fade`: aplicado ao tempo normalizado do fade do fundo; a saída é limitada a `0..=1` por controlar alpha.
- `sheet_scale`: aplicado ao tempo da animação de crescimento. O progresso alimenta a escala da folha e a opacidade sincronizada; alpha é limitado a `0..=1`, mas a geometria pode passar ligeiramente de 100% para curvas com overshoot positivo.
- `sheet_position`: aplicado separadamente ao progresso de assentamento calculado quando a escala alcança `sheet_settle_start_scale`; controla o deslocamento de 25% até zero no final.

---

# 4. Arquivos do patch desta etapa

| Arquivo | Ação | Responsabilidade |
|---|---|---|
| `src/easing.rs` | **NOVO** | Tipo `CubicBezier`, avaliação genérica e validação dos quatro controles. |
| `src/main.rs` | **MODIFICADO** | Registra o módulo `easing`; limita alpha do conteúdo quando a curva de escala faz overshoot. |
| `src/animation.rs` | **MODIFICADO** | Calcula curvas independentes do fundo, escala e posição. |
| `src/config.rs` | **MODIFICADO** | Desserializa arrays de curvas, valida intervalos e aceita chave legada `easing`. |
| `src/geometry.rs` | **MODIFICADO** | Usa `sheet_position` separado do progresso de escala. |
| `src/scene.rs` | **MODIFICADO** | Limita alpha da folha/sombra/borda ao intervalo válido sem eliminar overshoot geométrico. |
| `config/default.toml` | **MODIFICADO** | Define três arrays de curvas e inclui o link do editor nos comentários. |
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Formaliza o requisito genérico e incrementa a versão da SPEC. |
| `docs/03_PROJECT_STATUS.md` | **NOVO** | Este snapshot. |

Nenhum novo pacote foi adicionado ao `Cargo.toml`.

---

# 5. Compatibilidade de configuração

O parser mescla os valores fornecidos pelo usuário com o `config/default.toml` embarcado. Para permitir que a configuração criada antes desta alteração continue sendo lida, `AnimationConfig` mantém um campo opcional com nome serializado `easing` apenas para aceitar a chave antiga.

A chave legada não é mais usada para calcular animações. Os arrays novos, herdados dos defaults quando não existem no arquivo do usuário, passam a determinar as curvas. O arquivo de usuário não é reescrito automaticamente.

O usuário pode adicionar ou substituir a seção `[animation.curves]` para personalizar cada curva. Como os valores são mesclados por tabela, a ausência de um dos arrays mantém somente aquele default, enquanto arrays explicitamente definidos substituem o array completo.

---

# 6. Validação disponível no código (ainda não executada nesta sessão)

Foram adicionados testes unitários para:

- curva linear produzir progresso linear;
- endpoints exatos e ponto médio para `[0.85, 0.09, 0.15, 0.91]`;
- aceitação de Y fora de `0..=1` dentro do intervalo aprovado;
- rejeição de X fora de `0..=1`;
- fim de animação de fundo, escala e posição chegar a 1;
- geometrias de início/fim preservarem as condições já existentes.

**Não há resultado de `cargo test` desta etapa.** A próxima IA/usuário deve compilar e executar os testes no checkout real.

---

# 7. Pendências prioritárias

## P0 — Validar curvas configuráveis

1. Aplicar patch e conferir `git diff`.
2. `cargo check`.
3. `cargo test`.
4. Corrigir somente erros realmente encontrados, preservando strings e formatação fora do escopo.
5. Confirmar que uma configuração antiga contendo `animation.easing` ainda carrega.
6. Alterar temporariamente uma curva em `config.toml` e verificar que o efeito correspondente muda após reiniciar.
7. Testar a curva sugerida pelo usuário: `[0.85, 0.09, 0.15, 0.91]`.
8. Testar um overshoot, por exemplo `[0.34, 1.56, 0.64, 1.0]`, verificando escala e alpha.

## P1 — Validação visual geral

1. Testar backdrop fade, sheet scale e sheet position independentemente.
2. Confirmar que a folha termina centralizada e sem alpha inválido.
3. Confirmar que o layer-shell e o fallback continuam funcionando.
4. Confirmar o toggle de instância única após o patch de curvas.

## P2 — Biblioteca real de aplicativos

Somente após estabilização: descoberta `.desktop`, ícones reais, execução de aplicativos, pesquisa real, pastas/grupos, drag-and-drop e persistência.

---

# 8. Regras de trabalho e entrega

- Conferir o repositório real antes de modificar.
- Evitar mudanças desnecessárias em strings, comentários e formatação; o projeto é versionado.
- Cada entrega deve conter somente **um ZIP** com os arquivos novos/modificados, preservando os caminhos relativos.
- A documentação fica em `docs/` (minúsculo), nunca `DOC/`.
- Não enviar arquivos individuais em paralelo nem ZIPs duplicados.
- Não afirmar compilação ou runtime sem evidência.
- Atualizar SPEC apenas quando requisito/decisão aprovada mudar; atualizar o próximo snapshot numerado após etapa significativa.
