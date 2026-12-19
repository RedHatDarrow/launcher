# Ali Glass — Especificação do Projeto

> **Tipo de documento:** especificação funcional, visual e técnica  
> **Versão da especificação:** 2.1  
> **Data:** 19/12/2026  
> **Estado:** baseline de requisitos consolidada; decisões explicitamente pendentes estão marcadas como **A DEFINIR**.  
> **Idioma deste documento:** português (Brasil)

---

## 0. Instruções para IAs e colaboradores

Este documento é a **fonte de verdade dos requisitos do Ali Glass**. Uma IA que assumir o projeto em outro chat deve lê-lo integralmente antes de propor ou modificar código.

### 0.1 Como interpretar este documento

- **DEVE / NÃO DEVE:** requisito obrigatório.
- **DEVERIA:** recomendação forte; qualquer desvio precisa ser justificado.
- **PODE:** comportamento opcional ou extensível.
- **APROVADO:** decisão já confirmada pelo usuário.
- **A DEFINIR:** decisão que ainda precisa ser discutida com o usuário.
- **VALOR PADRÃO:** valor inicial pretendido; deve continuar configurável quando houver parâmetro correspondente.

### 0.2 Especificação não é relatório de progresso

Este documento descreve **o produto pretendido**, não comprova que todos os recursos já estejam implementados.

O estado real do desenvolvimento deve ser mantido em um segundo documento, separado, por exemplo:

- `NN_PROJECT_STATUS.md` — relatório numerado de estado do projeto. O prefixo é sequencial; neste primeiro relatório, o nome é `01_PROJECT_STATUS.md`. Ele registra etapa atual, recursos implementados, parcialmente implementados e pendentes; características reais do código; testes executados; erros conhecidos; próximos passos.

Quando esse segundo documento existir, a IA DEVE ler **os dois**:

1. `ALI_GLASS_SPEC.md` para saber o que o programa deve fazer;
2. o arquivo `NN_PROJECT_STATUS.md` com o maior prefixo numérico para saber o que já foi feito e em que estado está. No momento desta versão, o snapshot mais recente é `09_PROJECT_STATUS.md`.

Nunca se deve concluir que um requisito está implementado apenas porque aparece nesta especificação. A confirmação de implementação exige inspeção do código e/ou testes documentados no arquivo de estado.

### 0.3 Regras de manutenção da especificação

- Sempre que o usuário aprovar uma mudança de requisito, esta especificação DEVE ser atualizada.
- Não alterar silenciosamente uma decisão aprovada.
- Não transformar uma sugestão da IA em requisito aprovado sem confirmação do usuário.
- Preservar decisões anteriores que não tenham sido explicitamente substituídas.
- Registrar mudanças relevantes no histórico ao final do documento.
- Não inserir relatórios de compilação, bugs momentâneos ou listas de arquivos modificados nesta especificação; esses dados pertencem ao relatório numerado `NN_PROJECT_STATUS.md` mais recente.
- Se o código e esta especificação divergirem, registrar a divergência no documento de estado e propor a correção; não redefinir o requisito apenas para justificar o código existente.
- Os documentos de referência do projeto ficam na pasta `docs/`. O arquivo de especificação mantém o nome estável `ALI_GLASS_SPEC.md`.
- Os relatórios de estado são snapshots numerados: `01_PROJECT_STATUS.md`, `02_PROJECT_STATUS.md`, `03_PROJECT_STATUS.md` etc. Ao criar um novo snapshot relevante, usar o próximo número livre, preservar os anteriores e considerar o maior prefixo como o status atual. Não renomear nem sobrescrever um snapshot anterior.

---

# 1. Visão geral

## 1.1 Nome

**Ali Glass**.

## 1.2 Objetivo

Criar um lançador visual de aplicativos para Linux, escrito em Rust, especialmente integrado ao **Hyprland/Wayland**, com experiência visual inspirada no lançador de aplicativos do macOS e sistema de pastas/grupos inspirado nos lançadores de aplicativos da Samsung no Android.

O Ali Glass não deve ser apenas um executor de comandos ou uma caixa de pesquisa. Seu objetivo central é funcionar como uma **biblioteca visual, pesquisável e organizável de aplicativos instalados**.

O usuário deve poder:

- visualizar os aplicativos em uma grade de ícones;
- pesquisar aplicativos de forma rápida;
- alternar entre três apresentações: ícones, cartões e lista;
- criar e organizar pastas/grupos de aplicativos;
- abrir uma pasta e visualizar os aplicativos que ela contém;
- reorganizar os aplicativos e grupos;
- iniciar os aplicativos selecionados;
- preservar a organização pessoal entre execuções.

## 1.3 Referências de experiência e identidade visual

O projeto combina duas referências distintas:

1. **macOS Launchpad:** composição centralizada, grade limpa, ícones destacados, hierarquia visual, fundo que separa o lançador da área de trabalho e apresentação fluida.
2. **Pastas do lançador Samsung/Android:** agrupamento visual de aplicativos em pastas, abertura de pastas, nomes editáveis e organização por arrastar e soltar.

Essas referências são inspiração funcional e estética. O Ali Glass deve ter identidade própria e NÃO deve depender de código proprietário da Apple ou Samsung.

O aspecto pretendido é moderno, refinado, escuro/neutro, com transparência controlada, cantos contínuos aproximados por superellipse, sombras suaves e animações fluidas.

## 1.4 Plataforma-alvo

- Sistema: Linux.
- Sessão gráfica prioritária: Wayland.
- Compositor prioritário: Hyprland.
- Distribuição de referência para desenvolvimento e testes: CachyOS/Arch Linux.
- O comportamento em outros compositores Wayland pode ser suportado quando compatível com o protocolo layer-shell.
- X11 não é o alvo primário. Uma eventual compatibilidade X11 é uma decisão futura e não deve prejudicar a arquitetura Wayland-first.

---

# 2. Princípios arquiteturais

1. **Rust nativo:** a aplicação DEVE ser escrita em Rust.
2. **GPU para a interface:** a renderização visual e as animações DEVEM usar um renderer acelerado por GPU sempre que disponível.
3. **Wayland-first:** o layer-shell é o backend preferido no Hyprland.
4. **Fallback funcional:** quando o layer-shell não puder ser inicializado e o modo estiver em `auto`, o aplicativo DEVE tentar uma janela normal fullscreen e transparente.
5. **Configuração externa:** os principais parâmetros de aparência, geometria, comportamento e animação DEVEM ser controláveis por TOML.
6. **Configuração fora do ciclo de renderização:** o TOML é lido e interpretado na inicialização; não se deve fazer I/O nem desserialização TOML por quadro.
7. **Sem código legado obrigatório:** o projeto original Ali foi usado como referência funcional. Não é necessário manter sua arquitetura nem seu código. Só se deve reutilizar código antigo quando houver motivo técnico claro e revisão de segurança.
8. **Separação de responsabilidades:** configuração, geometria, animação, renderização, interface, descoberta de aplicativos, organização e execução devem ficar em módulos com responsabilidades bem definidas.
9. **Sem privilégios administrativos:** o programa deve funcionar como usuário normal e não deve solicitar `sudo` nem exigir instalação privilegiada para seu funcionamento normal.
10. **Evolução incremental:** a estrutura deve permitir acrescentar a biblioteca real de aplicativos e o sistema de pastas sem reescrever a camada visual.
11. **Instância única com comportamento toggle:** executar o programa deve abrir o launcher se não houver instância ativa; se já houver, a nova execução deve solicitar o fechamento da instância existente e encerrar sem criar outra interface.

## 2.1 Execução em instância única (toggle)

O Ali Glass DEVE se comportar como um launcher de instância única:

1. A primeira execução adquire o mecanismo de instância única e abre a interface.
2. Uma segunda execução do mesmo usuário envia uma solicitação `toggle` à instância ativa e termina sem abrir outra interface.
3. Ao receber a solicitação, a instância ativa fecha de forma graciosa pelo fluxo de mensagens do Iced (`Task` de saída), em vez de ser encerrada abruptamente.
4. Depois que a instância ativa terminar e liberar o endpoint, uma execução posterior deve abrir uma nova instância.
5. O comportamento deve ser idêntico usando Layer Shell ou o fallback de janela.
6. A ativação do toggle não deve depender de polling por quadro nem introduzir I/O no ciclo de renderização.

### Transporte IPC de referência

A implementação Linux deve usar um lock de arquivo e um socket Unix local no diretório apontado por `XDG_RUNTIME_DIR`:

- arquivo de lock: `ali-glass.lock`, permissões `0600`;
- o lock deve ser exclusivo, não bloqueante e mantido aberto durante toda a vida da instância principal;
- a implementação de referência usa `fs2::FileExt::try_lock_exclusive`; o lock do kernel é liberado automaticamente quando o descritor é fechado, inclusive após crash;
- o arquivo de lock é persistente no diretório de runtime e NÃO deve ser removido durante a limpeza normal;
- nome do socket: `ali-glass.sock`;
- permissões do socket: `0600`;
- o diretório de runtime deve ser privado e pertencer ao usuário atual;
- o comando IPC deve ser pequeno, definido e validado (atualmente `TOGGLE\n`);
- a instância principal deve receber o comando em uma thread/worker e convertê-lo em uma mensagem do Iced;
- não usar shell, processos auxiliares ou rede para implementar o toggle;
- somente o processo que adquiriu o lock exclusivo pode recuperar/remover um socket obsoleto; antes de removê-lo, deve confirmar que o caminho é realmente um socket e pertence ao usuário; nunca remover arquivos comuns ou links simbólicos;
- se o lock estiver ocupado, a segunda execução deve aguardar brevemente o socket ficar disponível e enviar o toggle; não deve remover nem substituir o endpoint ativo;
- não recorrer silenciosamente a um socket global em `/tmp` se `XDG_RUNTIME_DIR` estiver ausente ou inseguro; apresentar erro claro.

O endpoint IPC é interno e não é uma opção configurável pelo usuário nesta fase. A abstração deve permanecer isolada em um módulo próprio para permitir testes e eventual substituição do transporte.

---

# 3. Tecnologias e bibliotecas

## 3.1 Linguagem e edição Rust

- Linguagem: Rust.
- Edição pretendida: Rust 2024.
- MSRV de referência do projeto inicial: Rust 1.85 ou superior, sujeito à compatibilidade das dependências selecionadas.
- A versão mínima de Rust deve ser documentada e testada; não usar APIs mais novas sem atualizar explicitamente o MSRV.

## 3.2 Interface e renderer

### Iced

- Biblioteca de interface: **Iced 0.14.x**.
- Iced será responsável por widgets, estado da interface, eventos e composição da UI.
- O renderer `wgpu` deve ser habilitado.
- O projeto inicial usa o executor `thread-pool`, pois o Iced exige habilitar um executor quando `default-features = false`.
- As features Wayland, Canvas e suporte a imagens/SVG devem ser habilitadas conforme a necessidade real do projeto.

### wgpu

- **wgpu** é a camada de renderização GPU usada pelo Iced.
- Deve ser priorizado o backend GPU nativo disponível no sistema. Em CachyOS com GPU AMD/Mesa, Vulkan/RADV é o caminho preferencial quando disponível e funcional.
- Não fixar um backend de GPU sem necessidade. A seleção deve aproveitar a detecção e compatibilidade do wgpu.
- A aplicação deve lidar com falhas de inicialização do adaptador de forma clara; não deve fingir que houve aceleração GPU quando estiver usando fallback de software.

### iced_layershell

- Integração Wayland layer-shell: **`iced_layershell` 0.19.x**, com 0.19.1 como versão de referência inicial.
- Deve ser usado para apresentar o lançador como superfície layer-shell no Hyprland.

## 3.3 Configuração e serialização

- `serde` com derive para estruturas tipadas.
- `toml` para leitura do arquivo de configuração.
- A desserialização deve ocorrer na inicialização, e não dentro do ciclo de renderização.

## 3.4 Instância única

- `fs2` 0.4.x para adquirir um lock exclusivo de arquivo no Linux sem implementar chamadas `unsafe` próprias.
- O lock deve ser mantido durante toda a vida do processo principal; sua liberação é responsabilidade do fechamento do descritor e do kernel.
- O socket Unix permanece responsável apenas pela comunicação do comando toggle.

## 3.5 Bibliotecas futuras para aplicativos e ícones

A escolha final das dependências da biblioteca de aplicativos pode ser feita na etapa de implementação, desde que respeite estes requisitos:

- Ler os arquivos `.desktop` de acordo com as convenções XDG/Freedesktop.
- Resolver ícones usando os temas de ícones do ambiente Linux.
- Suportar, no mínimo, ícones rasterizados e SVG quando disponíveis.
- Iniciar aplicativos por uma API de desktop confiável (preferencialmente GIO ou mecanismo equivalente), sem montar comandos shell manualmente.
- Evitar reimplementar a especificação `.desktop` de forma incompleta.

A seleção das crates específicas para descoberta, leitura, resolução de ícones e execução DEVE ser registrada em `docs/design-decisions.md` quando aprovada.

---

# 4. Composição visual: fundo e folha

## 4.1 Duas camadas visuais

A interface deve ser composta por duas camadas visuais principais:

1. **Fundo / backdrop:** cobre toda a tela do monitor-alvo, com cor neutra e transparência.
2. **Folha / launcher sheet:** painel centralizado que contém a interface e os aplicativos.

A separação é conceitual e visual. A implementação PODE desenhar as duas camadas dentro de uma única superfície Wayland fullscreen usando o renderer GPU. Não é obrigatório criar duas superfícies Wayland independentes. A solução de uma única superfície é preferível quando simplifica composição, sincronização e animação.

A folha e todo o seu conteúdo devem participar de um único grupo de opacidade. `Backdrop` e `SheetSurface` são elementos de cena separados: o primeiro desenha o fundo fora dos bounds reservados para a folha; o segundo desenha a superfície e as sombras dentro do grupo. Os widgets são desenhados sobre `SheetSurface`. Um desenho GPU final com blending de destino multiplica os canais RGBA premultiplicados já renderizados, limitado aos bounds da folha e de suas sombras. A operação ocorre no render pass existente do Iced, sem leitura de pixels pela CPU e sem criar uma textura offscreen. O widget de multiplicação deve ser o último elemento visual do grupo.

## 4.2 Fundo / backdrop

O fundo DEVE:

- cobrir toda a área útil do monitor selecionado;
- usar preto (`#000000`) com opacidade mínima, para cobrir a saída sem escurecer visivelmente o wallpaper/desktop;
- preservar o máximo possível das cores e da luminosidade do conteúdo que está atrás da folha;
- entrar com fade-in suave;
- ficar atrás da folha;
- receber clique fora da folha quando `close_on_backdrop_click = true`.

**Valores padrão de referência:**

| Parâmetro | Valor |
|---|---:|
| Cor | `#000000` |
| Opacidade | `0.01` (1% opaco / 99% transparente) |
| Cobrir toda a saída | `true` |
| Duração do fade-in | `750 ms` |

A cor e a opacidade são aproximadas para atingir a intenção visual; não se deve afirmar que reproduzem exatamente o material ou a cor proprietária da Apple.

A paleta padrão é uma variante de vidro cinza-claro: a folha usa `#e4e7eC` com opacidade `0.95`, texto escuro e superfícies internas brancas em alphas moderados. O backdrop fullscreen usa preto (`#000000`) com opacidade `0.01` (99% transparente), evitando clarear ou escurecer perceptivelmente o desktop. Os valores hexadecimais e alphas são aproximações estáticas do Ali Glass, não valores oficiais publicados pela Apple ou pelo Cutefish. A Apple documenta `NSVisualEffectView` como um material semântico cuja aparência depende do material, modo de composição e configurações do sistema. O Cutefish documenta blur de backdrop no compositor e tint aplicado pela superfície cliente.

Referências de implementação visual:
- [Apple — NSVisualEffectView](https://developer.apple.com/documentation/appkit/nsvisualeffectview)
- [Apple — Human Interface Guidelines: Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
- [Cutefish — Architecture](https://cutefish.org/docs/architecture/)
- [Cutefish — novidades de novembro de 2026](https://cutefish.org/blog/whats-new-november-2026/)

O backdrop e a folha têm animações independentes. A área coberta pela folha e por suas sombras fica fora do retângulo de desenho do backdrop; isso impede que o passe de opacidade da folha modifique a transparência do backdrop. A folha, com opacidade configurada `0.95`, é quase opaca; o efeito de vidro vem principalmente do acabamento da superfície, bordas, brilho, sombras e, quando disponível, blur do conteúdo por trás dela via regra de layer do Hyprland. Cor/alpha sozinhos não implementam blur nem vibrancy.

O lançador DEVE continuar utilizável sem blur ou vibrancy do compositor. A integração com Hyprland é uma melhoria visual opcional, documentada na seção 7.9. O blur deve ser filtrado por alpha para não borrar a região do backdrop com opacidade de 1%; a folha, com opacidade de 95%, permanece elegível ao blur.

## 4.3 Folha / launcher sheet

A folha DEVE:

- aparecer centralizada na tela ao final da animação;
- ter aspecto de painel flutuante;
- ter cantos arredondados contínuos;
- permitir fundo/superfície com leve transparência;
- conter todos os controles da biblioteca dentro de sua área interna;
- crescer a partir de uma escala inicial menor, com deslocamento vertical, conforme a seção de animação.

**Valores padrão de referência:**

| Parâmetro | Valor |
|---|---:|
| Cor | `#e4e7eC` |
| Opacidade | `0.95` |
| Borda | `#FFFFFF` |
| Opacidade da borda | `0.72` |
| Espessura da borda | `1.2` logical px |

## 4.4 Cantos arredondados e superellipse

O usuário solicitou um arredondamento semelhante ao usado pelo macOS atual.

A implementação deve usar uma aproximação visual de cantos contínuos baseada em **superellipse**, com quatro arcos independentes amostrados e conectados em um único caminho.

Valores padrão de referência:

| Parâmetro | Valor |
|---|---:|
| Modelo | `superellipse` |
| Expoente | `4.4` |
| Segmentos por canto | `24` |
| Raio proporcional | `0.035` da menor dimensão da folha |
| Raio mínimo | `24` logical px |
| Raio máximo | `42` logical px |

O raio efetivo deve ser limitado ao intervalo configurado e nunca exceder metade da largura ou altura do painel.

**Limitação importante:** não se deve alegar que esse cálculo é o algoritmo proprietário exato da Apple. A função de canto contínuo e os shaders internos do macOS não são uma API aberta do projeto. O Ali Glass deve oferecer uma aproximação própria, visualmente consistente e configurável.

## 4.5 Sombra e brilho de borda

A folha deve possuir sombra suave em múltiplas camadas, sem contorno excessivamente forte.

Valores padrão de referência:

| Parâmetro | Valor |
|---|---:|
| Sombra ativada | `true` |
| Cor | `#000000` |
| Camadas | `6` |
| Opacidade por camada | `0.014` |
| Expansão inicial | `2.0` logical px |
| Expansão por camada | `2.2` logical px |
| Offset vertical inicial | `8.0` logical px |
| Offset vertical por camada | `1.5` logical px |

O brilho superior é configurável:

| Parâmetro | Valor |
|---|---:|
| Ativado | `true` |
| Cor | `#FFFFFF` |
| Opacidade | `0.38` |
| Espessura | `1.0` logical px |
| Offset vertical | `1.2` logical px |
| Início horizontal | `0.12` da largura |
| Fim horizontal | `0.88` da largura |

---

# 5. Geometria, tamanho e monitor

## 5.1 Monitor de destino

- Por padrão, o lançador DEVE abrir no monitor/saída atualmente ativa ou focada pelo compositor.
- No layer-shell, a configuração inicial deve utilizar o modo equivalente a `StartMode::Active`.
- A configuração PODE permitir selecionar uma saída específica por nome ou todas as saídas, caso a biblioteca suporte esses modos.
- A geometria deve ser calculada a partir do tamanho efetivo da saída em que a superfície foi configurada, não a partir de dimensões fixas codificadas no programa.
- Ao receber redimensionamento/configuração de saída, a geometria deve ser recalculada.

## 5.2 Dimensões relativas

A folha deve ocupar **80% da largura e 80% da altura disponíveis**, mantendo a proporção da tela.

### Limite máximo aprovado

O limite máximo é **80% de uma tela 4K UHD de 3840 × 2160**:

- largura máxima: **3072 logical px**;
- altura máxima: **1728 logical px**.

Esses limites são aprovados e substituem a proposta anterior de 2560 × 1440.

### Fórmula de geometria

Considerando:

- `W` = largura lógica da saída;
- `H` = altura lógica da saída;
- `F` = fração de ocupação (`0.80` por padrão);
- `MW` = largura máxima (`3072` por padrão);
- `MH` = altura máxima (`1728` por padrão).

Quando a proporção da saída deve ser preservada, usar um único fator:

```text
scale = min(F, MW / W, MH / H, 1.0)
final_width  = W * scale
final_height = H * scale
```

O cálculo deve evitar divisão por zero, NaN e dimensões negativas. Se o tamanho da saída ainda não estiver disponível no início da aplicação, deve ser usado um tamanho transitório seguro até o primeiro evento de configuração/redimensionamento.

**Exemplo 4K UHD:**

```text
Saída:       3840 × 2160
Fração:      0.80
Folha final: 3072 × 1728
```

A proporção da tela deve ser mantida em monitores 16:9, ultrawide e outros formatos. Os limites são máximos, não dimensões fixas.

## 5.3 Unidades

- Todas as medidas visuais e geométricas do TOML DEVEM ser expressas em **pixels lógicos**, salvo indicação explícita em contrário.
- Não misturar pixels físicos do painel e pixels lógicos do Wayland.
- A geometria deve acompanhar corretamente escala do compositor e HiDPI.

## 5.4 Padding interno

A folha deve possuir uma área interna virtual, dentro da qual ficam título, pesquisa, seletor de visualização e conteúdo.

O padding padrão é **10% por borda**, calculado em relação à dimensão final da folha:

| Borda | Valor padrão |
|---|---:|
| Esquerda | `0.10` |
| Direita | `0.10` |
| Superior | `0.10` |
| Inferior | `0.10` |

Portanto, a área útil de conteúdo corresponde inicialmente a cerca de 80% da largura e 80% da altura da folha. Cada borda deve ser configurável separadamente.

---

# 6. Animações

As animações de abertura são parte central da experiência. Devem ser suaves, temporizadas e independentes da taxa de quadros.

## 6.1 Princípio de temporização

- A animação deve usar tempo decorrido real (`Instant` ou mecanismo equivalente), não contagem fixa de quadros.
- Deve acompanhar o ciclo de frames do Iced/compositor.
- A duração deve permanecer consistente em monitores de 60, 120, 144 Hz ou outras taxas suportadas.
- Não usar `sleep`, temporizadores bloqueantes nem loops ocupados para animar.

## 6.2 Fundo

- O fundo começa a surgir em `t = 0`.
- Deve fazer fade de transparência zero até a opacidade configurada.
- Duração padrão: `750 ms`.

## 6.3 Folha

- A animação da folha começa aproximadamente **250 ms depois** do início da animação do fundo.
- Duração padrão do crescimento: `500 ms`.
- Escala inicial: `85%` da largura e altura finais.
- Escala final: `100%`.
- Curva padrão da escala e da posição: `[0.85, 0.09, 0.15, 0.91]`; a curva do fundo é independente.

## 6.4 Deslocamento vertical — requisito aprovado

O centro da folha começa deslocado para baixo em **25% da altura FINAL da folha**, em relação ao centro da tela.

Sequência obrigatória:

1. A folha inicia em 85% do tamanho final.
2. Seu centro está 25% da altura final abaixo do centro da tela.
3. Enquanto cresce até atingir 95% do tamanho final, mantém esse deslocamento vertical.
4. Ao atingir 95% do tamanho final, começa a transição de posição.
5. Durante os últimos 5% de crescimento (de 95% a 100%), a folha desliza progressivamente até o centro exato da tela.
6. Ao terminar, tamanho e posição devem estar no valor final: 100% e deslocamento vertical zero.

O deslocamento NÃO é 25% da altura atual animada; é 25% da altura final da folha. Isso mantém a distância de deslocamento consistente durante a expansão.

A escala horizontal e vertical deve evoluir proporcionalmente, sem deformar o painel.

## 6.5 Opacidade do grupo da folha

A folha, o conteúdo, as bordas, o brilho e as sombras DEVEM receber uma única opacidade de grupo, aplicada depois que todos esses elementos tiverem sido desenhados.

- O conteúdo deve ser desenhado com suas opacidades visuais normais; não animar individualmente o alpha de textos, ícones, controles ou superfícies internas.
- A cor da folha e os elementos internos são compostos primeiro no framebuffer da superfície Wayland.
- `SheetSurface`, conteúdo, bordas, brilho e sombras são desenhados dentro do grupo, depois do backdrop e antes do desenho de multiplicação.
- Um único desenho GPU final, usando blending de destino, multiplica os canais RGBA premultiplicados do grupo pelo progresso de opacidade da folha.
- A opacidade do grupo começa em `0.0` quando a animação da folha começa e chega a `1.0` ao final.
- O progresso de opacidade usa exatamente a mesma curva Bézier configurada em `sheet_scale`, sem segundo fade, reset, fade-out ou curva independente.
- A opacidade configurada em `[sheet].opacity` continua sendo a opacidade visual final da superfície; o multiplicador de grupo chega a `1.0` e não substitui esse valor.
- O desenho de multiplicação deve cobrir os limites da folha e de todas as sombras configuradas. O backdrop não deve estar presente nesses limites durante o passe, para que a opacidade da folha não altere a animação independente do fundo.
- O desenho de multiplicação deve ser executado depois da folha e de todo o conteúdo, sem I/O, readback de pixels para CPU ou alocação de textura por frame.
- `opaque()` do Iced pode continuar sendo usado para capturar eventos do mouse; ele NÃO é um mecanismo de opacidade visual.

O legado `content_follows_sheet_opacity` pode ser aceito silenciosamente ao carregar configurações antigas, mas é ignorado e não aparece no template padrão. A opacidade de grupo é sempre aplicada.

## 6.6 Valores e curvas configuráveis

A configuração deve permitir definir uma curva Bézier cúbica independente para cada propriedade animada:

- `backdrop_fade`: opacidade do fundo;
- `sheet_scale`: crescimento da folha;
- `sheet_position`: deslocamento/assentamento vertical da folha.

Cada curva é uma lista de quatro números no formato `[x1, y1, x2, y2]`, correspondentes aos dois pontos de controle da curva cúbica CSS. Os valores `x1` e `x2` DEVEM estar entre `0.0` e `1.0`; `y1` e `y2` PODEM sair do intervalo `0.0..1.0` para produzir overshoot, mas nesta versão DEVEM permanecer entre `-2.0` e `2.0` para limitar resultados extremos.

O programa DEVE implementar uma função genérica de cubic Bézier e calcular `y` para o tempo normalizado `x`, invertendo o componente `x` para encontrar o parâmetro da curva. A curva deve ser calculada a partir dos valores já carregados em memória; não deve haver leitura de TOML nem desserialização no ciclo de renderização. A avaliação deve ser determinística e suficientemente precisa para animação em tempo real.

Curvas padrão:

- `backdrop_fade = [0.215, 0.61, 0.355, 1.0]`;
- `sheet_scale = [0.85, 0.09, 0.15, 0.91]`;
- `sheet_position = [0.85, 0.09, 0.15, 0.91]`.

O usuário deve poder copiar os quatro valores de um editor de curvas e alterar qualquer propriedade animada sem modificar o código Rust. Editor sugerido: [Easing Wizard](https://easingwizard.com/).

A configuração também deve permitir alterar:

- duração do fade do fundo;
- atraso antes da folha;
- duração do crescimento;
- escala inicial;
- escala em que começa o assentamento/centralização;
- deslocamento vertical inicial em percentual;
- opacidade única pós-composição do grupo da folha, aplicada por um desenho GPU final com blending de destino.

## 6.7 Animação de fechamento

O comportamento exato de fechamento animado ainda está **A DEFINIR**. A abertura definida acima é obrigatória. Como padrão de UX, recomenda-se uma animação curta de saída coerente com a abertura, mas a duração, direção e possibilidade de desativá-la devem ser confirmadas antes de se tornarem requisito rígido.

---

# 7. Interface e modos de apresentação

## 7.1 Estrutura da folha

A composição principal deve reservar espaço para:

1. cabeçalho/título;
2. subtítulo ou texto auxiliar;
3. seletor de modo de visualização;
4. campo de pesquisa;
5. área rolável com aplicativos e pastas;
6. estado vazio quando a pesquisa não encontrar resultados.

A ordem e espaçamento devem ser configuráveis quando fizer sentido.

## 7.2 Três modos obrigatórios

O usuário deve poder alternar entre três formas de visualizar a biblioteca:

- **Ícones (`icons`):** grade de ícones, mais próxima do Launchpad.
- **Cartões (`cards`):** cartões com ícone, nome e metadados resumidos.
- **Lista (`list`):** linhas compactas com ícone e detalhes.

O modo padrão inicial é `icons`.

A troca de modo não deve alterar a organização subjacente nem os dados da biblioteca.

## 7.3 Valores padrão do modo Ícones

| Parâmetro | Valor |
|---|---:|
| Colunas | `6` |
| Espaçamento horizontal | `26` logical px |
| Espaçamento vertical | `28` logical px |
| Largura do tile | `98` logical px |
| Tamanho do ícone | `72` logical px |
| Raio do ícone | `20` logical px |
| Borda do ícone | `#FFFFFF`, opacidade `0.68`, largura `1.0` |
| Glifo substituto | `28` logical px |
| Fonte do nome | `13` logical px |
| Espaço ícone/nome | `9` logical px |

## 7.4 Valores padrão do modo Cartões

| Parâmetro | Valor |
|---|---:|
| Colunas | `3` |
| Espaçamento horizontal/vertical | `16` / `16` logical px |
| Largura do cartão | `255` logical px |
| Padding | `15` logical px |
| Tamanho do ícone | `52` logical px |
| Raio do ícone | `15` logical px |
| Escala do glifo substituto | `0.40` |
| Espaço ícone/texto | `14` logical px |
| Fonte do título | `16` logical px |
| Fonte da descrição | `12` logical px |
| Fonte da categoria | `11` logical px |
| Espaçamento entre textos | `5` logical px |
| Superfície | `#FFFFFF`, opacidade `0.42` |
| Borda | `#FFFFFF`, opacidade `0.78`, largura `1.0` |
| Raio da superfície | `16` logical px |

## 7.5 Valores padrão do modo Lista

| Parâmetro | Valor |
|---|---:|
| Espaçamento entre linhas | `8` logical px |
| Padding vertical/horizontal | `10` / `14` logical px |
| Tamanho do ícone | `38` logical px |
| Raio do ícone | `11` logical px |
| Glifo substituto | `15` logical px |
| Fonte do título | `15` logical px |
| Fonte da categoria | `12` logical px |
| Espaçamento entre textos | `3` logical px |
| Espaço ícone/texto | `14` logical px |
| Glifo de expansão | `›`, tamanho `22` logical px |
| Superfície | `#FFFFFF`, opacidade `0.48` |
| Borda | `#FFFFFF`, opacidade `0.78`, largura `1.0` |
| Raio da superfície | `16` logical px |

## 7.6 Pesquisa

A interface deve conter campo de pesquisa integrado à biblioteca.

Requisitos de produto:

- pesquisa rápida, incremental e sem botão de confirmação;
- pesquisa sobre aplicativos descobertos;
- resultados apresentados no modo de visualização selecionado;
- estado vazio configurável;
- não bloquear a thread da interface durante operações de busca ou atualização da biblioteca.

A pesquisa fuzzy deve ser adotada ou avaliada para tornar a busca tolerante a pequenas diferenças de escrita.

**Campos exatos pesquisáveis, priorização dos resultados, tratamento de acentos e comportamento de busca dentro de pastas são decisões a formalizar na etapa da biblioteca real.** Como direção, devem ser considerados nome, nome genérico, descrição, categoria e palavras-chave do `.desktop`.

## 7.7 Cores e tipografia padrão

A folha padrão é clara; portanto, textos e elementos de informação usam cores escuras para manter contraste.

| Elemento | Valor |
|---|---|
| Texto primário | `#20242A` |
| Texto secundário | `#5B6470` |
| Título | `29` logical px |
| Subtítulo | `14` logical px |
| Espaço título/subtítulo | `5` logical px |
| Espaço cabeçalho/conteúdo | `16` logical px |
| Espaço entre seções | `24` logical px |

Os textos padrão podem ser em inglês no template inicial, mas devem ser configuráveis. Uma estratégia de localização/i18n completa ainda está **A DEFINIR**.

### 7.8 Paleta padrão de vidro cinza-claro quase opaco

A paleta padrão aprovada pelo usuário usa backdrop preto praticamente transparente e uma folha cinza-clara quase opaca. Os valores hexadecimais e alphas são defaults visuais próprios do Ali Glass, não tokens oficiais da Apple, KDE ou Cutefish. A folha usa `#e4e7eC` com opacidade `0.95`; o backdrop usa `#000000` com opacidade `0.01`, para cobrir toda a saída sem clarear significativamente o desktop. O acabamento é harmonizado com texto grafite, superfícies brancas translúcidas, bordas claras e destaque azul.

| Elemento | Cor | Opacidade |
|---|---|---:|
| Backdrop | `#000000` | `0.01` |
| Folha | `#e4e7eC` | `0.95` |
| Borda da folha | `#FFFFFF` | `0.72` |
| Brilho superior | `#FFFFFF` | `0.38` |
| Sombra | `#000000` | `0.014` por camada |
| Texto primário | `#25292F` | `1.0` |
| Texto secundário | `#5B6470` | `1.0` |
| Pesquisa | `#FFFFFF` | `0.52` |
| Borda da pesquisa | `#FFFFFF` | `0.82` |
| Seleção da pesquisa | `#0A84FF` | `0.24` |
| Modo ativo | `#0A84FF` | `0.84` |
| Modo inativo | `#687382` | `0.12` |
| Modo hover | `#FFFFFF` | `0.56` |
| Borda de controles | `#FFFFFF` | `0.72` |
| Borda de ícones | `#FFFFFF` | `0.68` |
| Superfícies de cartões | `#FFFFFF` | `0.42` |
| Superfícies de lista | `#FFFFFF` | `0.48` |
| Bordas de cartões/lista | `#FFFFFF` | `0.78` |

A folha com opacidade `0.95` permite pouca influência visual do wallpaper através de sua superfície base. O backdrop não deve aplicar uma película perceptível sobre a saída. Os elementos internos usam brancos em alpha moderado para criar separação visual sem introduzir cores concorrentes. O azul `#0A84FF` é reservado a seleção e estado ativo. O blur e a vibrancy do desktop continuam sendo responsabilidades opcionais do compositor Hyprland, não do TOML.

### 7.9 Integração opcional com blur e vibrancy do Hyprland

A saturação do conteúdo desfocado não é controlada pelo TOML do Ali Glass. No Hyprland, `decoration.blur.vibrancy` aumenta a saturação das cores desfocadas e `vibrancy_darkness` controla a intensidade em áreas escuras. A opção `vibrancy` pertence à configuração global `decoration.blur`; a lista atual de efeitos de `hl.layer_rule()` permite ativar blur e definir `ignore_alpha`, mas não possui um parâmetro de vibrancy por layer.

Para o namespace `ali-launcher`, a regra de layer pode habilitar blur apenas nos pixels com alpha acima do limiar. Como o backdrop tem alpha `0.01` e a folha `0.95`, o limiar `0.03` deve deixar o backdrop sem blur e permitir blur na folha:

```lua
hl.layer_rule({
    match = { namespace = "ali-launcher" },
    blur = true,
    ignore_alpha = 0.03,
})
```

A vibrancy pode ser ajustada globalmente no Hyprland:

```lua
hl.config({
    decoration = {
        blur = {
            vibrancy = 0.30,
            vibrancy_darkness = 0.0,
        },
    },
})
```

**Limitação importante:** a vibrancy é global para as superfícies que recebem blur. Ela também afeta outras superfícies desfocadas do Hyprland, e não somente o Ali Glass. O projeto NÃO deve alterar automaticamente a configuração pessoal do Hyprland. A integração acima é opcional e deve ser aplicada pelo usuário. O efeito e o limiar de alpha precisam ser verificados visualmente no Hyprland da máquina-alvo.

Referências oficiais:
- [Hyprland — Config options: decoration.blur / vibrancy](https://wiki.hypr.land/configuring/core/config-options/)
- [Hyprland — Layer rules: blur / ignore_alpha](https://wiki.hypr.land/configuring/core/rules/layer-rules/)

---

# 8. Biblioteca real de aplicativos

Esta seção define o objetivo funcional futuro. A presença nesta especificação não significa que a descoberta e o lançamento reais já estejam implementados.

## 8.1 Descoberta de aplicativos

O lançador deve descobrir aplicativos gráficos instalados no ambiente Linux usando a hierarquia XDG/Freedesktop, incluindo diretórios de aplicativos do usuário e do sistema.

A implementação deve considerar pelo menos:

- `$XDG_DATA_HOME/applications`;
- diretórios `applications` correspondentes aos caminhos de `$XDG_DATA_DIRS`;
- caminhos padrão quando as variáveis XDG não estiverem definidas.

A descoberta deve interpretar os arquivos `.desktop` usando biblioteca adequada e tratar corretamente os campos definidos pela especificação Freedesktop.

A biblioteca deve filtrar entradas que não devam aparecer no menu, incluindo os casos aplicáveis de `Hidden=true` e `NoDisplay=true`, além de respeitar disponibilidade e visibilidade por ambiente quando possível.

## 8.2 Metadados de aplicativo

A estrutura interna de um aplicativo deve poder representar, conforme os dados disponíveis:

- identificador estável do desktop entry;
- nome localizado e nome genérico;
- comentário/descrição;
- categorias;
- palavras-chave;
- nome ou caminho do ícone;
- origem do `.desktop`;
- estado de disponibilidade;
- metadados necessários ao lançamento seguro.

Não depender de um nome de aplicativo como identificador único. A identidade deve ser estável o suficiente para preservar pastas e ordenação entre execuções.

## 8.3 Ícones

- Resolver nomes de ícones de acordo com o tema de ícones ativo no ambiente Linux.
- Preferir recursos de alta resolução compatíveis com o tamanho exibido.
- Aceitar formatos raster e SVG quando suportados.
- Fornecer fallback visual quando o ícone estiver ausente ou inválido.
- Não buscar ícones pela internet automaticamente.
- Decodificar e cachear ícones para evitar trabalho repetido durante a renderização.

## 8.4 Iniciar aplicativos

- O clique/ação de ativação deve iniciar o aplicativo associado ao desktop entry.
- Preferir GIO ou mecanismo equivalente que implemente corretamente a semântica do desktop entry.
- **Não** executar o conteúdo de `Exec` por meio de `sh -c` ou shell concatenado manualmente.
- Respeitar, quando suportado, terminal, argumentos, variáveis de ambiente, DBus activation e comportamento definidos pelo desktop entry.
- Falhas de lançamento devem ser tratadas sem encerrar o Ali Glass; apresentar feedback apropriado e registrar detalhes úteis.

---

# 9. Pastas e grupos de aplicativos

## 9.1 Objetivo

O lançador deve permitir ao usuário construir uma biblioteca própria usando pastas/grupos, com interação visual inspirada no agrupamento de aplicativos do Android/Samsung.

Pastas/grupos são parte central do produto, não apenas categorias derivadas dos arquivos `.desktop`.

## 9.2 Operações esperadas

A funcionalidade completa deve permitir:

- criar uma pasta/grupo;
- nomear e renomear uma pasta;
- abrir e fechar a pasta;
- adicionar aplicativos a uma pasta;
- remover aplicativos de uma pasta;
- mover aplicativos entre pastas e a área principal;
- reorganizar a ordem dos aplicativos;
- reorganizar a ordem das pastas;
- iniciar um aplicativo a partir da grade principal ou de uma pasta;
- manter a organização depois de fechar e reabrir o lançador.

Arrastar e soltar deve ser a interação visual principal para organizar itens, desde que seja implementado de maneira acessível e previsível. Deve haver alternativa por menu/contexto/ação explícita se drag-and-drop não for possível.

## 9.3 Representação visual de pastas

A pasta deve ser um item da grade/lista/cartões e indicar visualmente que contém outros aplicativos. Uma prévia em miniatura dos ícones internos é desejável para aproximar-se do comportamento de pastas de lançadores móveis.

Detalhes como número de ícones na prévia, animação de abertura, grade interna, limite de aplicativos e possibilidade de rolagem são **A DEFINIR**.

## 9.4 Decisões ainda pendentes para pastas

- Pastas aninhadas: **A DEFINIR**; não implementar sem decisão explícita.
- Um mesmo aplicativo pode aparecer em mais de uma pasta e também na raiz: **A DEFINIR**.
- Política ao desinstalar um aplicativo que está em uma pasta: **A DEFINIR**.
- Tags além das pastas: a ideia apareceu na exploração inicial, mas pastas/grupos são o requisito confirmado. Tags não são obrigatórias na primeira versão funcional.
- Critério para remover automaticamente pastas vazias: **A DEFINIR**.

---

# 10. Persistência dos dados

## 10.1 Separar preferências de organização

O arquivo `config.toml` deve conter **preferências e parâmetros do programa**: aparência, geometria, animações, backend, comportamento e apresentação.

A organização pessoal da biblioteca não deve ser misturada ao `config.toml`.

Deve existir um arquivo de dados separado para ordem, pastas/grupos e associações de aplicativos. Nome recomendado: `library.toml` ou `layout.toml`, dentro de `~/.config/ali-glass/`. O nome e o schema final ficam **A DEFINIR** quando a persistência da biblioteca for implementada.

## 10.2 Requisitos de persistência

- Preservar nomes e IDs de pastas.
- Preservar ordem de itens.
- Preservar associação app/pasta.
- Não perder a organização quando um aplicativo for temporariamente indisponível.
- Atualizar entradas descobertas quando aplicativos forem instalados/atualizados/removidos.
- Evitar sobrescrever dados de organização em caso de erro de leitura ou gravação.
- Preferir gravação atômica e permissões restritas.

---

# 11. Arquivo de configuração TOML

## 11.1 Caminho

Caminho preferido:

```text
$XDG_CONFIG_HOME/ali-glass/config.toml
```

Se `XDG_CONFIG_HOME` não estiver definido ou não for um caminho absoluto:

```text
~/.config/ali-glass/config.toml
```

## 11.2 Primeira execução e defaults

- O projeto deve manter um template padrão embutido no executável, recomendado em `config/default.toml`.
- Na primeira execução, criar o diretório e copiar o template para o caminho do usuário.
- Nunca sobrescrever automaticamente um arquivo de configuração existente.
- Se faltarem chaves, preencher os valores ausentes em memória usando os defaults embutidos.
- Campos desconhecidos, versões de schema incompatíveis e valores inválidos devem gerar diagnóstico claro.
- Quando o arquivo for inválido, preservar o arquivo original. O programa deve recorrer aos defaults seguros ou abortar com mensagem clara, conforme o tipo de erro; nunca destruir ou reescrever silenciosamente a configuração do usuário.
- A configuração é carregada uma vez na inicialização. Alterações exigem reiniciar o lançador na primeira implementação.
- Recarga a quente pode ser adicionada futuramente, mas não é requisito inicial.

## 11.3 Permissões

Em sistemas Unix:

- diretório de configuração: preferencialmente `0700`;
- arquivo `config.toml`: preferencialmente `0600`;
- criação segura sem sobrescrever arquivo existente;
- escrita temporária, se usada, deve ser resistente a colisões e links simbólicos.

## 11.4 Versionamento

O arquivo deve incluir `schema_version` (atualmente proposto como `1`). Mudanças incompatíveis de estrutura precisam de migração explícita ou fallback seguro, sem destruir as preferências do usuário.

## 11.5 Seções e parâmetros obrigatórios

O TOML deve cobrir, no mínimo, estas seções:

### `schema_version`

Versão do schema do arquivo.

### `[launcher]`

- `namespace`: namespace da superfície Wayland, default `ali-launcher`.
- `close_on_escape`: fechar com Escape, default `true`.
- `close_on_backdrop_click`: fechar ao clicar fora, default `true`.

### `[backend]`

- `mode`: `auto`, `layer_shell` ou `window`.
- **Padrão aprovado:** `auto`.

### `[layer_shell]`

- `layer`: padrão `overlay`;
- `output`: padrão `active`; deve permitir nome de saída e, se suportado, `all`;
- `keyboard_interactivity`: padrão `exclusive`;
- `exclusive_zone`;
- margens superior, direita, inferior e esquerda;
- largura e altura da superfície;
- âncoras (`top`, `bottom`, `left`, `right`);
- transparência de eventos.

### `[window_fallback]`

- `enabled`;
- `fullscreen`;
- `decorations`;
- `transparent`;
- `resizable`;
- `position`;
- `initial_width` e `initial_height`.

O fallback padrão deve ser uma janela fullscreen transparente, sem decoração e não redimensionável.

### `[rendering]`

- `antialiasing`;
- futuras opções de renderer/adaptador, apenas se houver necessidade comprovada.

### `[layout]`

- `screen_fraction = 0.80`;
- `preserve_screen_aspect_ratio = true`;
- `max_width = 3072.0`;
- `max_height = 1728.0`;
- `max_size_unit = "logical_pixels"`;
- `padding_left`, `padding_right`, `padding_top`, `padding_bottom`, todos `0.10` por padrão.

### `[animation]`

- `[animation.curves]` com curvas independentes `backdrop_fade`, `sheet_scale` e `sheet_position`, cada uma no formato `[x1, y1, x2, y2]`;
- `backdrop_fade_ms = 750`;
- `sheet_delay_ms = 250`;
- `sheet_growth_ms = 500`;
- `sheet_initial_scale = 0.85`;
- `sheet_settle_start_scale = 0.95`;
- `sheet_initial_vertical_offset_percent = 25.0`;
- A opacidade do grupo da folha é sempre aplicada pelo renderer e acompanha `sheet_scale`; não há mais chave configurável para ativá-la/desativá-la.
- `content_follows_sheet_opacity` é aceito apenas como chave legada em configurações existentes e ignorado.

### `[background]`

- `covers_output = true`;
- cor `#000000`;
- opacidade `0.01` (99% transparente).

### `[sheet]`

- cor `#e4e7eC`;
- opacidade `0.95`;
- forma `superellipse`;
- expoente `4.4`;
- segmentos por canto `24`;
- proporção do raio `0.035`;
- raio mínimo `24.0`;
- raio máximo `42.0`;
- cor, opacidade e espessura da borda.

### `[sheet.shadow]`

- ativação;
- cor;
- número de camadas;
- opacidade por camada;
- expansão inicial e incremento;
- deslocamento vertical inicial e incremento.

### `[sheet.top_highlight]`

- ativação;
- cor;
- opacidade;
- largura;
- offset vertical;
- frações inicial e final da largura.

### `[colors]`

- `text_primary = "#25292F"`;
- `text_secondary = "#5B6470"`.

### `[ui]`

- `default_view = "icons"`;
- título/cabeçalho;
- subtítulo;
- placeholder da pesquisa;
- texto de estado vazio;
- tamanhos tipográficos;
- espaçamentos do cabeçalho e das seções.

### `[ui.search]`

- fonte;
- padding vertical/horizontal;
- raio;
- cor e opacidade de fundo;
- cor, opacidade e largura da borda;
- cor e opacidade de seleção.

### `[ui.mode_switch]`

- rótulos para Ícones, Cartões e Lista;
- gap;
- tipografia;
- padding;
- raio;
- cores/opacidades ativo, inativo e hover;
- borda.

### `[ui.icons]`

- colunas;
- espaçamentos horizontal/vertical;
- largura do tile;
- tamanho do ícone;
- raio;
- borda;
- tamanho de glifo substituto;
- fonte do rótulo;
- distância entre ícone e rótulo.

### `[ui.cards]`

- colunas;
- espaçamentos;
- largura e padding;
- tamanho/raio do ícone;
- escala de glifo;
- distâncias entre ícone e texto;
- fontes de título, descrição e categoria;
- espaçamento interno;
- cor/opacidade da superfície;
- borda;
- raio da superfície.

### `[ui.list]`

- espaçamento entre linhas;
- padding vertical/horizontal;
- tamanho/raio do ícone;
- glifo substituto;
- fontes;
- distâncias entre textos;
- glifo de expansão e tamanho;
- cor/opacidade da superfície;
- borda;
- raio da superfície.

## 11.6 Desempenho da configuração

A arquitetura deve seguir este fluxo:

```text
config.toml
    ↓ (uma vez na inicialização)
TOML parser + Serde
    ↓
validação e merge com defaults
    ↓
estruturas Rust tipadas em memória
    ↓
UI / geometria / animação / renderer
```

- A leitura do TOML não deve acontecer por frame.
- A desserialização não deve acontecer dentro de `view`, `draw`, `update` de animação ou callback de renderização.
- Os módulos devem receber referências às estruturas tipadas necessárias.
- Cores e outros valores que exigem conversão devem ser convertidos/cacheados na inicialização, quando possível.
- A configuração deve ser clonada apenas quando necessário; evitar cópias grandes por quadro.

Ler o TOML na inicialização e consultar a configuração já carregada em memória não deve causar perda de desempenho perceptível.

---

# 12. Arquitetura de software desejada

A estrutura exata pode evoluir, mas as responsabilidades devem permanecer separadas. Uma organização de referência:

```text
ali-glass/
├── Cargo.toml
├── Cargo.lock
├── config/
│   └── default.toml
├── docs/
│   ├── ALI_GLASS_SPEC.md       # requisitos normativos e estáveis
│   ├── 01_PROJECT_STATUS.md    # primeiro snapshot histórico
│   ├── 02_PROJECT_STATUS.md    # segundo snapshot histórico
│   ├── NN_PROJECT_STATUS.md    # snapshots numerados; usar o maior prefixo
│   └── design-decisions.md
└── src/
    ├── main.rs                 # inicialização e escolha de backend
    ├── config.rs               # TOML, defaults, validação e XDG
    ├── animation.rs            # relógio e progressos de animação
    ├── easing.rs               # avaliação genérica de curvas Bézier cúbicas
    ├── geometry.rs             # geometria responsiva da folha
    ├── scene.rs                # fundo, folha, bordas, sombras e superellipse
    ├── opacity.rs              # desenho GPU de opacidade global pós-composição
    ├── ui.rs                   # layout, widgets e modos de apresentação
    ├── apps/                   # descoberta, modelo, ícones e lançamento
    ├── library/                # pastas, ordenação e persistência
    └── search/                 # indexação e busca
```

Os diretórios `apps`, `library` e `search` representam a separação desejada para a implementação completa; não indicam que esses módulos já existam.

### Responsabilidades

- `main.rs`: ler configuração, selecionar backend, iniciar a aplicação e tratar fallback.
- `config.rs`: localizar, carregar, mesclar, validar e expor configuração.
- `animation.rs`: animações baseadas em tempo e curvas configuradas.
- `easing.rs`: função genérica de cubic Bézier, sem dependência externa.
- `geometry.rs`: dimensões finais, escala animada, deslocamento e centralização.
- `scene.rs`: desenho separado do backdrop (`Backdrop`) e da superfície da folha/sombras (`SheetSurface`), mais cálculo dos bounds de sombra.
- `opacity.rs`: desenho wgpu final que multiplica a opacidade do grupo da folha no render pass existente.
- `ui.rs`: estrutura visual e três modos de apresentação; widgets são renderizados sem fade individual.
- `apps/`: descobrir e representar aplicativos, resolver ícones e iniciar processos via APIs apropriadas.
- `library/`: grupos/pastas, ordenação e persistência das escolhas do usuário.
- `search/`: pesquisa incremental e índice de metadados.

---

# 13. Desempenho e suavidade

## 13.1 Renderização

- Usar Iced com renderer `wgpu`.
- Priorizar aceleração de GPU disponível no sistema.
- Antialiasing habilitado por padrão.
- Não realizar I/O síncrono durante renderização.
- Não fazer parsing de TOML durante animações.
- Evitar alocações repetitivas e decodificação de ícones a cada quadro.
- Cachear texturas/ícones depois de carregados.
- Executar descoberta de aplicativos e leitura de arquivos fora do caminho crítico de renderização.

## 13.2 Animações

- Usar o relógio monotônico e timestamps de frame.
- Não depender de FPS fixo para calcular posição/escala.
- Não usar loops de busy-wait.
- Não bloquear a thread da UI com operações de disco, descoberta de aplicativos ou decodificação pesada.

## 13.3 Metas

A experiência deve ser visualmente suave na máquina de referência e adaptar-se à taxa de atualização da saída.

Meta de referência: manter animações fluidas a 60 Hz e aproveitar taxas maiores quando disponíveis, sem impor um teto artificial de 60 FPS.

Medições reais de uso de CPU/GPU, latência de abertura e consumo de memória devem ser registradas no documento de estado durante testes. Não inventar benchmarks sem medição.

## 13.4 Perfil de release

O perfil inicial de release usa:

- `opt-level = 3`;
- LTO thin;
- `codegen-units = 1`;
- remoção de símbolos (`strip = "symbols"`);
- `panic = "abort"`.

Mudanças nesse perfil devem ser justificadas por testes, tamanho ou desempenho.

---

# 14. Segurança e confiabilidade

O Ali Glass deve ser tratado como aplicativo desktop comum, executado com os privilégios do usuário.

Requisitos:

- não exigir `sudo` para compilar, executar ou instalar em escopo de usuário;
- não criar serviços de sistema, daemons, timers ou autostart sem consentimento explícito;
- não coletar telemetria;
- não estabelecer conexões de rede sem necessidade e consentimento explícito;
- não coletar credenciais ou acessar keyrings sem uma funcionalidade futura que justifique e seja aprovada;
- tratar nomes, comentários, categorias, ícones e outros metadados dos `.desktop` como dados não confiáveis;
- não executar `Exec` concatenando texto em shell;
- validar caminhos e valores vindos da configuração;
- preservar arquivos do usuário em caso de erro;
- utilizar escrita atômica/segura para dados persistentes;
- não executar scripts de build ou dependências com privilégios administrativos.

Dependências devem ser mantidas no `Cargo.lock` para builds reproduzíveis. Auditorias automatizadas de dependências devem fazer parte da manutenção, por exemplo com `cargo audit`, quando disponível.

---

# 15. Critérios de aceitação do produto

A versão completa só deve ser considerada alinhada a esta especificação quando os critérios abaixo forem atendidos e testados.

## 15.1 Backend e monitor

- [ ] No Hyprland, abrir como layer-shell no layer Overlay por padrão.
- [ ] Selecionar a saída ativa/focada.
- [ ] Capturar teclado no modo configurado (padrão exclusivo).
- [ ] Em `backend.mode = "auto"`, usar fallback fullscreen se layer-shell falhar e fallback estiver habilitado.
- [ ] Em modo `layer_shell`, não abrir janela alternativa silenciosamente.
- [ ] Em modo `window`, usar a janela configurada.

## 15.2 Instância única (toggle)

- [ ] Primeira execução adquire o socket privado em `XDG_RUNTIME_DIR` e abre a interface.
- [ ] Segunda execução envia `TOGGLE\n` à instância ativa e termina sem abrir uma segunda interface.
- [ ] A instância ativa fecha de forma graciosa ao receber o toggle.
- [ ] Uma execução posterior, depois do fechamento completo, consegue abrir novamente.
- [ ] O comportamento funciona tanto com Layer Shell quanto com fallback de janela.
- [ ] O lock exclusivo e o socket têm permissões `0600`.
- [ ] O arquivo de lock permanece no runtime dir; o lock do kernel é liberado no encerramento/crash.
- [ ] O socket só é removido quando o processo adquiriu o lock e confirmou que é um socket pertencente ao usuário.
- [ ] Socket obsoleto é recuperado sem corrida entre duas inicializações; arquivo comum ou symlink nunca é removido.
- [ ] Não há polling nem operações de disco no ciclo de renderização para detectar o toggle.

## 15.3 Geometria

- [ ] Fundo cobre toda a saída.
- [ ] Folha final centralizada.
- [ ] Folha usa 80% da saída, respeitando o máximo 3072 × 1728 logical px.
- [ ] Em 3840 × 2160 logical px, a folha final é 3072 × 1728 logical px.
- [ ] Proporção da saída preservada.
- [ ] Padding interno de 10% em cada borda por padrão.
- [ ] Redimensionar a saída recalcula dimensões.

## 15.4 Animação

- [ ] Fundo inicia com fade-in.
- [ ] Folha começa 250 ms depois do início do fundo.
- [ ] Folha começa em 85% do tamanho final.
- [ ] Centro começa 25% da altura final abaixo do centro da tela.
- [ ] Deslocamento permanece até a folha atingir 95% do tamanho final.
- [ ] Centralização ocorre durante os últimos 5% de crescimento.
- [ ] Folha termina com escala 100% e centro exato da tela.
- [ ] Folha, conteúdo, bordas, brilho e sombras recebem uma única opacidade pós-composição.
- [ ] A opacidade do grupo começa em zero e acompanha continuamente a mesma curva Bézier da escala até chegar a um.
- [ ] Não há fade individual dos widgets nem alteração da opacidade do backdrop dentro dos bounds do grupo.
- [ ] Testar a animação sobre aplicações claras e escuras para verificar ausência de salto de opacidade.
- [ ] Movimento é baseado em tempo e não em número fixo de quadros.

## 15.5 Visualização

- [ ] Fundo translúcido neutro.
- [ ] Folha com cantos superellipse suaves.
- [ ] Borda, sombras e brilho configuráveis.
- [ ] Modo Ícones funcional.
- [ ] Modo Cartões funcional.
- [ ] Modo Lista funcional.
- [ ] Pesquisa filtra os itens apresentados.
- [ ] Layout respeita o padding virtual interno.

## 15.6 Configuração

- [ ] Primeira execução cria `config.toml` sem sobrescrever arquivo existente.
- [ ] Caminho XDG é respeitado.
- [ ] Defaults são aplicados a chaves ausentes.
- [ ] Valores inválidos geram mensagem clara e não corrompem a configuração.
- [ ] Alterar valores configuráveis não exige recompilar o programa.
- [ ] Nenhum acesso a disco/desserialização TOML ocorre por frame.

## 15.7 Biblioteca real

- [ ] Descoberta de `.desktop` nos diretórios XDG.
- [ ] Ícones reais resolvidos pelo tema do sistema.
- [ ] Pesquisa sobre metadados dos aplicativos.
- [ ] Aplicativos são iniciados sem shell manual.
- [ ] Pastas criadas, renomeadas, abertas e fechadas.
- [ ] Aplicativos movidos entre raiz e pastas.
- [ ] Ordem e grupos persistem depois de reiniciar.

---

# 16. Testes exigidos

## 16.1 Testes unitários de geometria

Cobrir, no mínimo:

- preservação da proporção em 16:9;
- preservação da proporção em ultrawide;
- aplicação do limite 3072 × 1728;
- cálculo de 3072 × 1728 para uma saída 3840 × 2160;
- início em 85%;
- deslocamento inicial de 25% da altura final;
- início da centralização ao atingir 95%;
- centralização final exata;
- entradas de dimensão zero ou inválida tratadas com segurança.

## 16.2 Testes unitários de animação

- endpoints de cada curva;
- durações zero;
- atraso da folha;
- fade de fundo;
- progressão e fim da animação;
- independência da taxa de frames.

## 16.3 Testes de configuração

- parse do template padrão;
- criação do arquivo na primeira execução;
- não sobrescrever arquivo existente;
- merge de chaves ausentes com defaults;
- rejeitar versão de schema desconhecida;
- validar cores, opacidades, dimensões e enumerações;
- preservar configuração inválida original;
- validar permissões de arquivo/diretório em Unix.

## 16.4 Testes de integração/aceitação

No CachyOS/Hyprland:

- testar layer-shell Overlay;
- testar seleção do monitor focado;
- testar fallback de janela;
- testar escala e HiDPI;
- testar tela 4K e ultrawide, se disponíveis;
- verificar captura do teclado e fechamento;
- observar fluidez sem presumir FPS ou consumo não medidos.

---

# 17. Escopo e decisões pendentes

Os seguintes temas ainda precisam de decisões específicas antes de serem tratados como requisitos rígidos:

1. **Pastas aninhadas:** permitir ou não uma pasta dentro de outra.
2. **Duplicação de aplicativos:** permitir o mesmo app na raiz e em múltiplas pastas.
3. **Prévia de pasta:** quantidade e disposição dos ícones na miniatura.
4. **Abertura de pasta:** tamanho, animação, comportamento de retorno e fechamento.
5. **Tags:** se serão adicionadas além das pastas.
6. **Categorias automáticas:** filtros baseados nas categorias Freedesktop e seu lugar na UI.
7. **Ordenação:** manual, alfabética, por categoria, frequência/recência ou combinação.
8. **Favoritos e recentes:** necessidade e posição na interface.
9. **Persistência do modo de visualização:** se a última escolha do usuário deve substituir o default do TOML.
10. **Fechamento animado:** curva, duração e reversão da abertura.
11. **Localização:** idioma padrão e estratégia de tradução.
12. **Blur do wallpaper:** integração futura opcional com Hyprland.
13. **Atalho global:** mecanismo de ativação do lançador; provavelmente será configurado pelo Hyprland, mas ainda não há integração própria aprovada.
14. **Política de atualização da biblioteca:** atualização ao abrir, monitoramento de diretórios ou comando manual.
15. **Critério de remoção de entradas obsoletas:** comportamento quando um aplicativo é desinstalado.

A IA não deve inventar respostas definitivas para esses pontos. Pode propor opções e recomendações, mas deve marcar a decisão como pendente até confirmação do usuário.

---

# 18. Diretrizes de desenvolvimento para a próxima IA

Ao continuar o projeto:

1. Ler esta especificação e também o `NN_PROJECT_STATUS.md` de maior prefixo numérico dentro de `docs/`.
2. Inspecionar o estado real do repositório antes de editar qualquer arquivo.
3. Não presumir que os patches de conversas anteriores ainda estão aplicados; verificar o conteúdo atual.
4. Não substituir arquivos completos quando uma alteração localizada for suficiente.
5. Ao entregar correções, disponibilizar preferencialmente apenas os arquivos novos/modificados, preservando os caminhos relativos do projeto.
6. Informar exatamente quais arquivos foram alterados e por quê.
7. Nunca afirmar que compilou, testou ou executou algo sem realmente fazê-lo.
8. Solicitar ao usuário os resultados de `cargo check`, `cargo test` ou execução quando o ambiente da IA não permitir validar.
9. Manter `cargo check` e `cargo test` verdes antes de avançar para novas funcionalidades, sempre que possível.
10. Ao concluir uma etapa relevante, criar o próximo snapshot `NN_PROJECT_STATUS.md` dentro de `docs/`, incrementando o prefixo numérico, preservando snapshots anteriores e registrando apenas testes realmente executados e pendências.
11. Atualizar esta especificação somente quando requisitos ou decisões forem alterados/aprovados.
12. Preservar a configuração TOML como interface principal de personalização; evitar espalhar constantes visuais pelo código.
13. Não introduzir dependências grandes sem justificar seu papel, custo, maturidade e impacto na compilação.
14. Não trocar Iced/wgpu/layer-shell sem apresentar uma justificativa técnica e discutir a mudança com o usuário.

---

# 19. Histórico de alterações desta especificação

| Versão | Data | Alteração |
|---|---|---|
| 1.0 | 19/12/2026 | Primeira consolidação da visão, arquitetura, geometria, animações, aparência, configuração TOML, biblioteca de aplicativos, pastas, desempenho, segurança e critérios de aceitação. Inclui limite máximo aprovado de 3072 × 1728 logical px e deslocamento inicial de 25%. |
| 1.1 | 19/12/2026 | Define a pasta `docs/` para os documentos de referência e a convenção de snapshots numerados `NN_PROJECT_STATUS.md`; o status inicial é `01_PROJECT_STATUS.md`. |
| 1.2 | 19/12/2026 | Define o comportamento de instância única: primeira execução abre; execuções subsequentes enviam toggle para fechar a instância ativa. Especifica IPC por socket Unix privado em `XDG_RUNTIME_DIR` e critérios de aceitação. |
| 1.3 | 19/12/2026 | Refinamento de segurança da instância única: adiciona lock exclusivo de kernel via `fs2`, separa o lock persistente do socket IPC e define recuperação de socket obsoleto sem corrida entre inicializações concorrentes. |
| 1.4 | 19/12/2026 | Substitui nomes de easing fixos por curvas Bézier cúbicas independentes e configuráveis para fade do fundo, escala da folha e posição da folha; define formato `[x1, y1, x2, y2]`, suporte a overshoot limitado e ferramenta de edição sugerida. |
| 1.5 | 19/12/2026 | Atualiza os valores padrão da paleta escura para uma aproximação visual do painel Apps do macOS e do glass do Cutefish; documenta que cores/alphas fixos não reproduzem os materiais semânticos, blur e vibrancy nativos. |
| 1.6 | 19/12/2026 | Substitui a folha escura por uma superfície de vidro branco fosco translúcido, ajusta textos para tons escuros e harmoniza pesquisa, controles, cartões, lista, bordas e brilho com a superfície clara. |
| 1.7 | 19/12/2026 | Substitui o vidro branco por uma paleta de vidro cinza neutro centrada em `#A4A7AC`; harmoniza backdrop, bordas, textos, pesquisa, controles, cartões e lista com tons neutros levemente frios. |
| 1.8 | 19/12/2026 | Define backdrop branco com 1% de opacidade para minimizar o clareamento da tela e folha cinza-clara `#C4C7CC` com 60% de opacidade; harmoniza os controles claros e documenta blur seletivo por alpha e vibrancy global opcional do Hyprland. |
| 1.9 | 19/12/2026 | Define backdrop preto `#000000` a 1% e folha `#e4e7eC` a 95%; harmoniza controles, superfícies, bordas e textos em torno do cinza-claro e aprova timings de animação de 750/250/500 ms, preservando as curvas Bézier configuradas. |
| 2.0 | 19/12/2026 | Define opacidade única pós-composição para toda a folha (superfície, conteúdo, bordas, brilho e sombras), controlada continuamente pela mesma curva Bézier da escala. Especifica um desenho GPU de multiplicação do destino, bounds incluindo sombras e separação do backdrop para evitar que ele receba a opacidade da folha. A chave `content_follows_sheet_opacity` passa a ser legada e ignorada. |
| 2.1 | 19/12/2026 | Formaliza a separação dos elementos de cena `Backdrop` (fundo fora dos bounds da folha) e `SheetSurface` (superfície e sombras dentro do grupo), com widgets desenhados acima e o desenho GPU de multiplicação como último elemento visual. |

---

## Resumo normativo

O Ali Glass deve ser um lançador/biblioteca visual de aplicativos Linux, escrito em Rust, baseado em Iced + wgpu e integrado preferencialmente ao Hyprland via layer-shell. Deve apresentar um backdrop fullscreen translúcido e uma folha centralizada, com proporção da saída, dimensão de 80% limitada a 3072 × 1728 logical px, padding interno padrão de 10%, cantos superellipse e animação de entrada definida nesta especificação. Deve oferecer visualizações em ícones, cartões e lista, pesquisa e, na versão funcional completa, descoberta de aplicativos `.desktop`, ícones reais, execução segura, pastas/grupos criados e organizados pelo usuário e persistência da biblioteca. O executável deve ter comportamento de instância única toggle: primeira execução abre e a segunda solicita o fechamento da instância ativa por IPC local. Os principais parâmetros devem ser lidos de `~/.config/ali-glass/config.toml` (respeitando XDG), carregados uma vez para estruturas Rust em memória e nunca consultados no ciclo de renderização.
