# Ali Glass — Especificação do Projeto

> **Tipo de documento:** especificação funcional, visual e técnica  
> **Versão da especificação:** 3.57  
> **Data:** 02/01/2027  
> **Estado:** baseline normativa 3.55; **novo modo Minimalista (`[ui].minimalist`, padrão `false`), habilitável pelo cartão do layout Configurações**: quando ligado, o título/subtítulo do canto superior esquerdo e os ícones de layout do canto superior direito **somem**, e a navegação de layout passa para a própria barra de pesquisa — à **esquerda**, no lugar da lupa, o **ícone do layout de apresentação atual** (clique avança para o próximo layout, pulando Configurações; cor neutra e só assume a cor atual de texto — preta no dia, branca à noite — sob o cursor, **sem azul**); à **direita**, no lugar dos «…» pontos, a **engrenagem** de Configurações com o mesmo estilo (clique abre Configurações e, clicando de novo, volta ao layout anterior; com Configurações aberto, o botão de layout também volta ao layout anterior); ambos os botões usam **o mesmo tamanho da lupa**. O glifo do botão esquerdo Minimalista fica **centralizado exatamente no centro da posição da lupa do modo normal**: a caixa do botão mantém a altura da caixa de botão lateral (a altura da barra permanece idêntica nos dois modos) mas sua **largura passa a ser a do glifo**, de modo que o centrado do glifo na caixa cai no mesmo ponto do centro da lupa no modo normal (correção do deslocamento à direita a pedido do usuário). Consequentemente o **placeholder da barra passa a nomear o layout ativo** — «Search Applications - Icons» (traço antes do nome) —, pois o título deixa de existir no modo Minimalista (seções 7.2, 7.6 e 11.5); **a grade de Ícones passa a ter 8 colunas por padrão** (antes 7) e o passo horizontal passa de 2,42× para 2,39× o tamanho do ícone, para que a oitava coluna caiba na largura utilizável da folha no ícone padrão 128 num monitor 4K sem que o ajuste de encaixe a reduza de volta a 7 (seção 7.2); **o símbolo no centro de cada tile mede 50% da altura do ícone e fica perfeitamente centralizado nos dois eixos — `tile_glyph_size = ícone / 2` —, e as chaves que o dimensionavam (`placeholder_glyph_size` de `[ui.icons]` e `[ui.list]`, `glyph_scale` de `[ui.cards]` e `glyph_size` de `[ui.settings]`) são aposentadas (removidas do schema; configs existentes continuam a carregar). O glifo vive numa caixa quadrada que cresce com ele e é centrada no tile, de modo que o centrado é geométrico nos dois eixos**; **todos os rótulos da interface usam o peso normal (400) — Inter Variable regular —, encerrando o peso de ênfase medium (500); nenhum peso ≥ 500 existe mais na interface**; **a largura do cartão do layout Cartões é derivada do tamanho do ícone — exatamente `3 × ícone + 2 × padding` (três larguras de ícone mais o padding dos dois lados); a chave `[ui.cards].width` é aposentada (removida do schema; configs existentes continuam a carregar — a chave é descartada na carga) —, de modo que o cartão acompanha o ciclo de tamanho de ícone do layout Configurações**; **a tipografia é UNA para todos os layouts, ancorada na grade de ícones — cada layout desenha seu rótulo principal (nome do app em Cartões/Lista, título nos cartões de Configurações, rótulo na grade) no MESMO tamanho de referência da grade de ícones no ícone de 128 (24 px), isto é, no seu próprio tamanho de ícone padrão (128 Ícones, 96 Cartões, 80 Lista e 80 Configurações); ao mudar o tamanho do ícone a fonte escala linearmente como na grade de Ícones (piso 10 px) e o texto secundário (descrição/categoria) permanece **~3/4 do principal, arredondado ao inteiro recomendado mais próximo** (escada par 8/10/12/14/16/18/20/22/24…, a escala MDN/Material estendida proporcionalmente; piso 8) — nunca um tamanho fracionário; as chaves `title_font_size`/`description_font_size`/`category_font_size`/`value_font_size` de `[ui.cards]`, `[ui.list]` e `[ui.settings]` são aposentadas (removidas do schema; configs existentes continuam a carregar)**; as chaves `title_font_size`/`description_font_size`/`category_font_size`/`value_font_size` de `[ui.cards]`, `[ui.list]` e `[ui.settings]` são aposentadas (removidas do schema; configs existentes continuam a carregar)**; **a proporção do rótulo do ícone passa a 3/16 (0,1875 × ícone) — rótulos inteiros para todos os presets, 24 px no ícone padrão 128 — e a chave morta `[ui.icons].label_font_size` é aposentada (removida do schema; configs existentes continuam a carregar)**; **os tamanhos padrão de ícone passam a ser os escolhidos pelo usuário e gravados no default embutido: 128 (layout Ícones, antes automático), 96 (Cartões, antes 52), 80 (Lista, antes 38) e 80 (Configurações, antes 38) — as chaves permanecem autoritativas (`icon_size = 0` continua sendo o modo automático)**; **as superfícies de cartões, linhas de lista e cartões de configurações têm a espessura da borda reduzida pela metade (`border_width` 1.0 → 0.5 logical px), a pedido do usuário; a borda da folha (1.2) e as bordas da barra de pesquisa, do `ViewModeSwitch` e do tile de ícone permanecem inalteradas**; **toda a interface usa a família de fontes Inter Variable e todos os rótulos usam o peso normal (400) — nenhum peso de ênfase ≥ 500 existe mais**; **o ciclo de tamanho de ícone do layout Configurações usa Auto mais os intervalos padrão 32–256 (passo 16), e o símbolo de lápis de uma opção modificada fica à esquerda do rótulo de valor, que permanece ancorado à direita do cartão sem se mover**; **em todos os layouts o espaço entre a barra de pesquisa e os objetos da apresentação é a metade do espaço entre a barra de pesquisa e o limite superior da folha**, derivado da geometria consolidada da folha (`layout.section_spacing` descontinuado/ignorado); **todas as grades (Ícones, Cartões e Configurações) têm cada linha — inclusive a última, incompleta — na largura total da grade**, de modo que o primeiro elemento de cada linha permanece alinhado na mesma coluna e a última linha nunca é centralizada (o bloco da grade como um todo continua centralizado na folha); **qualquer clique do mouse em qualquer ponto/superfície/objeto/botão da superfície devolve o foco de teclado ao campo de pesquisa** (seção 7.6) — o campo é o único alvo de digitação do lançador; a **barra de pesquisa ocupa a primeira linha do `HeaderLayer`**, ao meio — entre o título (à esquerda) e o seletor de modo (à direita) —, com o **texto interno centralizado** (conteúdo digitado e placeholder) e a **lupa desenhada como vetor** (anel da lente + cabo) em vez do círculo simples; o acabamento visual das superfícies de apresentação segue o estilo do **LaunchOS**: cada tile de ícone é um squircle com gradiente vertical derivado da cor do aplicativo, sombra suave e realce de hover — e o tile sob o cursor ganha uma **ampliação sutil (~5%) com sombra mais profunda**, o gesto de "o ícone se ergue sob o ponteiro" da referência (seção 7.2, UI-02); os **pontos de paginação** revelam uma **cápsula de vidro** ao receberem o cursor (seção 7.2, UI-04); e as superfícies de cartões/linhas/cartões de configurações recebem sombra correspondente que as eleva da folha (seção 7.2); o fundo passa ao scrim escuro ~30% do LaunchOS; as **cores da barra de pesquisa e da cápsula dos pontos voltam aos materiais do tema** — a pílula usa `[ui.search].background_color`/`border_color` (vidro claro no dia, vidro escuro à noite) e o conteúdo as cores de texto do tema —, revertendo o vidro azul `#2C6CA5` com conteúdo branco a pedido do usuário, mantendo a geometria da pílula, a lupa vetorial, a regra de escala 4K e o placeholder «Search Applications» (seções 7.6 e 7.8), enquanto a folha/foreground permanece inalterada. O layout **Ícones** distribui os aplicativos numa **grade fixa de colunas × linhas ao estilo do LaunchOS** — tamanho do ícone definido no cartão de Configurações (autoritativo; as colunas se ajustam para caber) ou automático nas proporções da referência quando `icon_size = 0`, grade centralizada com largura máxima (`max_grid_width`) e dois estilos de transbordo selecionáveis (`grid_mode`): rolagem contínua ou páginas fixas com indicador (`scroll`/`pages`); em modo `pages` cada página renderiza **apenas os itens da própria página** e tem a altura ajustada à área de apresentação disponível, mantendo o indicador sempre visível sem extrapolar a folha ou o monitor (seção 7.2); em modo `pages` a **roda do mouse** avança/retorna páginas (um entalhe por página, limitado nas extremidades) e a **escolha do estilo de grade é persistida** no estado da sessão, sobrevivendo à reexecução (seções 7.2 e 11.7). O estado da interface da sessão anterior (último layout de **apresentação** aberto — o layout Configurações **não** conta como último layout usado —, tema ativo e estilo de grade de ícones) é persistido em `$XDG_STATE_HOME/ali-glass/state.toml` e sobrescreve o `config.toml` na inicialização (seção 11.7). Nos cartões do layout Configurações o rótulo que contém o valor do parâmetro (fundo azul `value_chip_color`, texto branco) é **ancorado à direita do cartão**, respeitando todos os valores de padding/borda do cartão (seção 7.2). A largura do cartão do layout Configurações é derivada em runtime (metade do conteúdo disponível) e a grade colapsa para uma coluna única quando esse cartão ficaria abaixo do mínimo — largura física de `min_card_width_inches` polegadas lida do EDID do kernel (independente do compositor) ou, quando o kernel não informa tamanho físico, o limite passa a ser `min_card_width_fallback_fraction` da largura lógica da tela (padrão 10%; seção 7.2). A configuração é uma **pilha de três camadas** — default embutido no executável (carregado primeiro), config do usuário em `$XDG_CONFIG_HOME/ali-glass` (criada na primeira execução com **exemplos comentados**, sem nenhuma chave habilitada, editável, com precedência sobre o default) e config da sessão atual em `$XDG_STATE_HOME/ali-glass` (contém **apenas a diferença** em relação ao config do usuário, gravada quando as opções do layout Configurações mudam, com precedência sobre a do usuário); cada camada mantém os três arquivos de configuração (`config.toml`, `theme_day.toml`, `theme_night.toml`); uma opção alterada na sessão é marcada no layout Configurações com uma cor distinta de modificação e um símbolo de gravação (lápis) que a persiste no config do usuário, tornando-a o default daquele usuário (seção 11.6). A arquitetura de composição por camadas da seção 4 permanece aprovada. **Toda mudança solicitada pelo usuário deve ser validada por um screenshot do estado que foi alterado, analisado e conferido contra o resultado esperado antes de ser declarada concluída** (seções 16.5 e 18, item 22). Detalhes de implementação e decisões de produto ainda pendentes estão marcados como **A DEFINIR**.  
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
2. o arquivo `NN_PROJECT_STATUS.md` com o maior prefixo numérico para saber o que já foi feito e em que estado está. O snapshot mais recente após a aprovação desta versão é `10_PROJECT_STATUS.md`. Antes de qualquer alteração de código, conferir se existe snapshot posterior no checkout real.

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
- alternar entre as apresentações: ícones, cartões, lista e configurações;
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


## 2.2 Arquitetura visual orientada a camadas

A composição visual do Ali Glass DEVE ser concebida como uma **árvore ordenada de camadas e grupos**, e não como um único widget monolítico nem como um conjunto de retângulos cuja geometria dependa mutuamente.

Uma camada representa uma unidade visual com identidade, propriedades e ciclo de vida próprios. Um grupo representa uma composição hierárquica de camadas que pode receber transformações ou efeitos aplicados ao resultado conjunto. Uma camada lógica NÃO implica, por si só, uma superfície Wayland, um widget Iced ou uma textura GPU exclusiva.

A arquitetura DEVE distinguir explicitamente:

- **camada lógica:** unidade visual independente e identificável;
- **grupo de composição:** conjunto hierárquico de camadas tratado como uma unidade para transformações, recorte ou efeitos de grupo;
- **primitiva/widget de desenho:** mecanismo concreto usado para desenhar uma camada;
- **alvo de renderização GPU:** framebuffer ou textura onde uma ou mais camadas são desenhadas.

Esses conceitos NÃO DEVEM ser tratados como sinônimos. A implementação deve permitir várias camadas lógicas desenhadas diretamente no mesmo alvo GPU quando isso for suficiente.

### Regras fundamentais

1. Cada camada DEVE ter propriedades visuais próprias e não depender dos detalhes internos de outra camada para desenhar-se.
2. A ordem de composição DEVE ser explícita e determinística. A ordem de criação acidental dos widgets não deve ser a única fonte de verdade do z-order.
3. Uma camada NÃO DEVE alterar acidentalmente opacidade, geometria, visibilidade, animação, recorte ou interação de outra camada.
4. Transformações e efeitos de grupo PODEM ser herdados pelos descendentes, mas essa herança deve ser explícita e previsível.
5. Camadas filhas DEVEM poder ter propriedades e animações locais que se somem às propriedades herdadas do grupo, segundo regras documentadas.
6. Uma camada pode ser adicionada, removida, ocultada ou substituída sem exigir uma reescrita dos renderers das outras camadas.
7. Novas camadas e grupos DEVEM poder ser acrescentados no futuro sem alterar o contrato fundamental do backdrop, da folha e do conteúdo.
8. Nenhuma camada visual futura deve ser presumida como pertencente ao grupo de opacidade de entrada da folha; sua associação deve ser declarada.

## 2.3 Propriedades comuns das camadas

A arquitetura DEVE oferecer um modelo comum de propriedades, utilizando somente as propriedades que fizerem sentido para cada tipo de camada:

- visibilidade/ativação;
- opacidade local;
- posição e sistema de coordenadas;
- escala e demais transformações suportadas;
- dimensões e limites visuais;
- ordem de composição (z-order);
- recorte/máscara, quando aplicável;
- efeitos visuais, quando aplicáveis;
- política de recebimento de eventos e hit-testing;
- trilhas de animação associadas às propriedades animáveis.

A presença de uma propriedade no modelo comum não obriga todas as camadas a implementá-la. Por exemplo, o backdrop cobre a saída inteira e não usa a geometria da folha; uma camada de tooltip pode usar posição e opacidade, mas não precisa de dimensões fixas configuradas pelo usuário.

A opacidade local de uma camada e a opacidade de um grupo são conceitos distintos. A opacidade de grupo DEVE ser aplicada ao resultado já composto do grupo quando a semântica visual exigir uma única transparência para todos os seus descendentes. Não é equivalente a multiplicar separadamente a opacidade de cada filho, pois filhos sobrepostos ou semitransparentes podem produzir resultados diferentes.

## 2.4 Árvore de camadas de referência

A hierarquia lógica inicial aprovada é:

```text
SceneRoot
├── BackdropLayer                         z-base
├── SheetAssemblyGroup                    acima do backdrop
│   ├── SheetSurfaceLayer                 superfície, borda, brilho e sombras
│   └── ContentLayer                      conteúdo funcional da folha
│       ├── HeaderLayer                   título, texto auxiliar, pesquisa e seletor
│       └── PresentationLayer             exatamente um modo ativo
│           ├── IconGrid
│           ├── CardGrid
│           └── ListView
├── FolderOverlayGroup                    acima da folha/conteúdo
│   ├── FolderSurfaceLayer
│   └── FolderContentLayer
└── GlobalOverlayRoot                     overlays futuros acima do conteúdo normal
    ├── ContextMenuLayer
    ├── DragPreviewLayer
    ├── TooltipLayer
    ├── DialogLayer
    └── NotificationLayer
```

Essa árvore define responsabilidades e relações de composição, não exige que cada item seja uma textura ou um widget independente. `SheetAssemblyGroup` é um grupo de composição/transformação que contém a camada visual da folha e o conteúdo. `SheetSurfaceLayer` e `ContentLayer` continuam sendo camadas lógicas distintas, com propriedades locais independentes.

`FolderOverlayGroup` fica acima da folha e do conteúdo na ordem de composição. Ele utiliza a geometria da folha como referência/âncora para posicionamento, mas possui visibilidade, opacidade e animação próprias. Não deve ser afetado automaticamente pelo fade de entrada da folha. A forma como uma pasta acompanha transformações de folha durante uma transição ainda ativa deve ser definida pelo compositor, sem acoplar sua animação local à animação da folha.

Os elementos de `GlobalOverlayRoot` são pontos de extensão arquitetural. Não significa que menus, previews, tooltips, diálogos e notificações devam ser implementados agora. A prioridade exata entre esses overlays poderá ser refinada quando cada funcionalidade for especificada; sua ordem, contudo, deve ser centralizada e explícita.

## 2.5 Separação entre camadas e recursos GPU

A implementação DEVE priorizar composição direta no alvo existente quando não houver necessidade de isolar uma camada ou grupo.

Uma textura intermediária/offscreen DEVE ser usada quando necessária para obter a semântica correta de um efeito aplicado ao resultado composto de um grupo, como opacidade pós-composição, blur de grupo, máscara ou outro efeito que não possa ser reproduzido corretamente por desenho direto.

Regras obrigatórias:

- NÃO alocar uma textura GPU por camada lógica por padrão.
- NÃO alocar ou destruir texturas a cada frame de animação.
- Reutilizar alvos intermediários enquanto tamanho, formato e dispositivo GPU permitirem.
- Redimensionar/recriar recursos somente quando necessário, por exemplo após mudança de dimensão da saída ou perda do dispositivo.
- Incluir nos limites do alvo intermediário todos os efeitos que ultrapassem a geometria-base, como sombras, glow e blur, sem recorte prematuro.
- Limpar o alvo intermediário com transparência antes de desenhar o grupo isolado.
- Manter o backdrop fora do alvo isolado da folha.
- Evitar readback de pixels para a CPU.
- Manter consistência de alpha premultiplicado e das operações de blending em toda a cadeia.

A decisão de isolar uma camada/grupo deve ser motivada pela semântica visual ou por medição, não pela mera existência de uma camada lógica.

---

# 3. Tecnologias e bibliotecas

## 3.1 Linguagem e edição Rust

- Linguagem: Rust.
- Edição pretendida: Rust 2024.
- MSRV de referência do projeto inicial: Rust 1.85 ou superior, sujeito à compatibilidade das dependências selecionadas.
- A versão mínima de Rust deve ser documentada e testada; não usar APIs mais novas sem atualizar explicitamente o MSRV.

## 3.2 Interface e renderer

### Rune

- Biblioteca de interface e renderização: **Rune** (crates `rune` / `rune-host`), framework nativo de UI acelerado por GPU.
- Rune é responsável por widgets (`El`), estado da interface (`AppSpec` + `Cx`), eventos e composição da UI.
- O renderer é acelerado por GPU; o backend é selecionado automaticamente pelo Rune. Em CachyOS com GPU AMD/Mesa, Vulkan/RADV é o caminho preferencial quando disponível e funcional.
- A aplicação deve lidar com falhas de inicialização do adaptador de forma clara; não deve fingir que houve aceleração GPU quando estiver usando fallback de software.
- A integração Wayland layer-shell é fornecida pelo backend `wlr-layer-shell` do próprio Rune (`OverlaySpec` + `OverlayOptions`), sem crate externa de layer-shell.
- A API do Rune é pré-1.0 e sofre churn; a dependência é fixada por revisão exata (`rev`) no `Cargo.toml` e o upgrade exige revalidação.

### Decisão de migração (Iced → Rune)

- A especificação 3.0 definia Iced 0.14 + wgpu + `iced_layershell` 0.19. A pedido do usuário, a pilha de UI foi convertida para Rune.
- Justificativa: consolidar interface, renderização GPU e layer-shell Wayland em um único framework, eliminando a crate externa `iced_layershell` e a necessidade de um patch vendor em `iced_wgpu` para opacidade de grupo.
- A arquitetura de camadas da seção 4 permanece válida; passa a ser expressa com `El` (raiz = backdrop, folha = `El` filho posicionado) em vez de widgets Iced.
- Referências remanescente a "Iced/wgpu" no corpo desta SPEC devem ser lidas como "Rune" até a revisão textual completa.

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

# 4. Composição visual e arquitetura de camadas

## 4.1 Princípio geral de composição

O Ali Glass é uma cena visual composta por camadas independentes, ordenadas e potencialmente agrupadas. A composição inicial possui quatro níveis funcionais principais:

1. **BackdropLayer:** fundo fullscreen, atrás de todas as demais camadas.
2. **SheetSurfaceLayer / SheetAssemblyGroup:** superfície visual da folha e grupo que organiza sua entrada.
3. **ContentLayer:** cabeçalho e apresentação selecionada (biblioteca em ícones, cartões ou lista; ou configurações).
4. **FolderOverlayGroup:** pasta/grupo aberto sobre a folha, formando um subgrupo visual.

A arquitetura também deve reservar um ponto de composição para overlays futuros, como menus de contexto, previews de arrastar e soltar, tooltips, diálogos e notificações.

A hierarquia de referência completa está na seção 2.4. Esta seção define o comportamento visual normativo de cada camada.

## 4.2 BackdropLayer — fundo fullscreen independente

O backdrop DEVE:

- cobrir integralmente a área útil da saída selecionada, de uma borda à outra;
- ser desenhado como uma camada independente da geometria, posição, escala, recorte e bounds da folha;
- permanecer presente também na região que a folha ocupará, inclusive antes, durante e depois da animação de entrada;
- usar preto (`#000000`) com opacidade mínima por padrão, preservando o máximo possível das cores e da luminosidade do desktop;
- entrar com fade-in próprio, iniciado em `t = 0`;
- permanecer atrás da folha, do conteúdo, das pastas e dos overlays;
- receber clique fora das regiões interativas superiores quando `close_on_backdrop_click = true`.

**Valores padrão de referência:**

| Parâmetro | Valor |
|---|---:|
| Cor | `#000000` |
| Opacidade final | `0.01` (1% opaco / 99% transparente) |
| Cobertura | toda a saída (`true`) |
| Duração do fade-in | `750 ms` |

A cobertura fullscreen NÃO PODE ser implementada excluindo-se a área atual, futura ou estimada da folha. O backdrop não deve ser dividido em faixas ao redor da folha como estratégia para evitar um efeito de composição. A geometria da folha não deve participar do cálculo dos limites do backdrop. Se a chave `[background].covers_output` for mantida no TOML, seu valor para o launcher padrão DEVE ser `true`; `false` não pode reativar a exclusão da região da folha.

A opacidade do backdrop é calculada somente a partir de sua própria opacidade configurada e de sua própria trilha de animação. O fade, a escala, o deslocamento, a opacidade e os efeitos da folha NÃO DEVEM modificar o alpha nem a cor do backdrop.

A cor e a opacidade são aproximações visuais; não se deve afirmar que reproduzem exatamente materiais proprietários da Apple ou de outro produto. Cor/alpha sozinhos não implementam blur nem vibrancy.

O lançador DEVE continuar utilizável sem blur ou vibrancy do compositor. A integração opcional com Hyprland continua documentada na seção 7.9. O blur do compositor deve ser filtrado por alpha para não borrar a região de backdrop com opacidade de 1%; a folha, com opacidade final de 95%, permanece elegível ao blur.

## 4.3 SheetSurfaceLayer — superfície da folha

A camada da superfície DEVE:

- desenhar a superfície visual da folha;
- possuir cor, opacidade final, borda, forma, brilho, sombras e efeitos próprios;
- usar a geometria calculada para a folha, sem determinar os limites do backdrop;
- participar do `SheetAssemblyGroup` durante a animação de entrada padrão;
- poder receber animações locais no futuro sem exigir alterações no renderer de conteúdo.

**Valores padrão de referência:**

| Parâmetro | Valor |
|---|---:|
| Cor | `#e4e7eC` |
| Opacidade final | `0.95` |
| Borda | `#FFFFFF` |
| Opacidade da borda | `0.72` |
| Espessura da borda | `1.2` logical px |

Os requisitos de superellipse, sombra e brilho definidos nas seções 4.6 e 4.7 permanecem aplicáveis à superfície da folha.

## 4.4 SheetAssemblyGroup — composição e entrada da folha

`SheetAssemblyGroup` é um grupo de composição que organiza a superfície e o conteúdo da folha. Ele não substitui a identidade lógica das camadas descendentes.

Na abertura padrão:

- o grupo recebe a escala e o deslocamento definidos na seção 6;
- o grupo recebe uma única opacidade pós-composição;
- a superfície e o conteúdo são desenhados primeiro com suas aparências locais normais;
- o resultado conjunto é composto sobre o backdrop;
- o backdrop não faz parte do grupo nem do alvo intermediário usado para isolar a folha.

A animação de entrada padrão deve manter a experiência existente: superfície, cabeçalho, controles e apresentação aparecem conjuntamente como um grupo, com escala, posição e opacidade sincronizadas conforme a seção 6. Isso NÃO impede animações locais independentes nas camadas descendentes. Uma animação local pode ser adicionada a título, pesquisa, seletor ou apresentação sem alterar as trilhas do backdrop ou da superfície; a composição deve respeitar tanto o efeito herdado do grupo quanto o efeito local.

A opacidade do grupo deve ser aplicada ao resultado já composto de `SheetSurfaceLayer` e `ContentLayer`. A semântica NÃO DEVE ser simulada multiplicando separadamente o alpha de cada widget ou filho, pois elementos sobrepostos ou semitransparentes podem gerar resultado diferente.

## 4.5 ContentLayer — conteúdo independente do renderer

O conteúdo da folha é uma camada lógica distinta da superfície. Deve poder ser reorganizado, substituído e animado sem modificar o código responsável por desenhar a superfície, as sombras ou o backdrop.

A estrutura interna de referência é:

```text
ContentLayer
├── HeaderLayer  (uma linha: Title à esquerda · Search ao meio · ViewModeSwitch à direita)
│   ├── Title
│   ├── Subtitle / AuxiliaryText
│   ├── Search
│   └── ViewModeSwitch
└── PresentationLayer
    ├── IconGrid
    ├── CardGrid
    ├── ListView
    └── SettingsPanel
```

### HeaderLayer e título

O título NÃO deve ser implementado dentro do renderer exclusivo de ícones, cartões, lista ou configurações. Deve pertencer a `HeaderLayer`, que é comum aos quatro modos.

O subtítulo do cabeçalho (`Subtitle / AuxiliaryText`) deve corresponder ao rótulo do layout de apresentação ativo. Os rótulos vêm do mesmo conjunto configurável do `ViewModeSwitch` (`[ui.mode_switch]`), de modo que título e subtítulo descrevam sempre o modo atual (Ícones, Cartões, Lista ou Configurações).

Título, subtítulo, campo de pesquisa e seletor de modo podem ter propriedades e trilhas de animação locais. Isso permite alterar a apresentação ativa sem reconstruir ou duplicar o cabeçalho. A presença e o posicionamento exatos de cada controle continuam sujeitos aos requisitos da seção 7, mas sua separação arquitetural está aprovada.

### PresentationLayer

`PresentationLayer` representa o modo de apresentação atualmente selecionado. Exatamente um dos renderers abaixo deve estar ativo por vez:

- `IconGrid` — modo Ícones (`icons`);
- `CardGrid` — modo Cartões (`cards`);
- `ListView` — modo Lista (`list`);
- `SettingsPanel` — modo Configurações (`settings`).

A troca de modo NÃO deve modificar a biblioteca, IDs, ordem, associação a pastas nem os dados subjacentes. O renderer ativo pode possuir layout, dimensões, espaçamentos e animação local próprios. Os três modos de biblioteca (Ícones, Cartões e Lista) devem consumir o mesmo modelo de conteúdo e não manter cópias divergentes da biblioteca. O modo Configurações não consome a biblioteca: apresenta entradas de configuração e não filtra pelos termos de pesquisa.

O conteúdo deve permanecer recortado à área útil da folha, salvo elementos cuja expansão para fora da folha seja explicitamente definida como overlay. Um renderer não deve desenhar por cima de `FolderOverlayGroup` ou dos overlays globais.

## 4.6 Cantos arredondados e superellipse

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

## 4.7 Sombra e brilho de borda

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

Sombras e brilho pertencem à composição visual da superfície da folha e DEVEM participar da opacidade de grupo de `SheetAssemblyGroup`. Seus limites devem ser incluídos no alvo intermediário quando o grupo for isolado.

## 4.8 FolderOverlayGroup — pastas e grupos sobre a folha

Quando o usuário abrir uma pasta/grupo de aplicativos, o Ali Glass DEVE apresentá-la como uma composição sobreposta à folha principal, criando uma sensação visual de subgrupo.

A pasta aberta:

- deve ser desenhada acima de `SheetSurfaceLayer` e `ContentLayer`;
- deve possuir superfície e conteúdo próprios;
- deve possuir visibilidade, opacidade, geometria e trilhas de animação independentes;
- deve usar a geometria da folha como referência/âncora para posicionamento;
- deve receber prioridade de composição e hit-testing sobre o conteúdo principal nas regiões que cobrir;
- não deve provocar, por si só, novo fade ou transformação do backdrop;
- não deve ser incluída automaticamente na opacidade de entrada de `SheetAssemblyGroup`;
- deve permitir que a folha permaneça visualmente reconhecível atrás dela, salvo efeito adicional explicitamente aprovado.

O grupo da pasta pode ser isolado em alvo GPU próprio quando sua opacidade ou outro efeito de grupo exigir isso. Tal isolamento não é obrigatório apenas por existir uma pasta.

O comportamento de abertura/fechamento, dimensões, miniatura, limite de itens, rolagem e outras regras de produto continua sujeito à seção 9. Pastas aninhadas permanecem **A DEFINIR**; a existência de grupos de composição na engine não aprova, por si só, pastas aninhadas na biblioteca.

## 4.9 GlobalOverlayRoot e camadas futuras

A arquitetura DEVE admitir novas camadas acima da folha e das pastas sem reorganizar o compositor inteiro. Entre as extensões previstas estão:

- menus de contexto;
- preview de drag-and-drop;
- tooltips;
- diálogos e confirmações;
- notificações;
- outros elementos transitórios que venham a ser aprovados.

Esses elementos são pontos de extensão, não requisitos de implementação imediata. Cada camada futura deve declarar seu grupo, ordem, política de interação, sistema de coordenadas e regras de herança de propriedades. A ordem entre tipos de overlay deve ser explícita e centralizada, nunca dependente de uma sequência incidental de chamadas `view()`.

## 4.10 Composição GPU e opacidade de grupo

A composição deve respeitar esta ordem conceitual:

1. desenhar `BackdropLayer` diretamente sobre a área de saída inteira, com seu alpha atual;
2. desenhar `SheetSurfaceLayer` e `ContentLayer` em um alvo transparente isolado quando a opacidade de `SheetAssemblyGroup` precisar ser aplicada pós-composição;
3. aplicar uma única vez a opacidade do grupo ao resultado combinado da superfície, conteúdo, bordas, brilho e sombras;
4. compor o resultado da folha sobre o backdrop;
5. desenhar `FolderOverlayGroup` e os overlays globais segundo o z-order explícito.

O alvo intermediário da folha NÃO deve conter pixels do backdrop. Deve ser limpo para transparência antes de desenhar a superfície e o conteúdo. A textura composta deve conservar alpha correto e usar blending compatível com alpha premultiplicado.

A operação de opacidade de grupo deve multiplicar o resultado premultiplicado do grupo, incluindo seu alpha, pelo progresso de grupo e então compô-lo sobre o destino. Não deve multiplicar o framebuffer de destino sob a folha. Em termos conceituais, o resultado é a folha já composta com alpha de grupo sobre o backdrop:

\[
C_{final}=\alpha_g C_g+(1-\alpha_g)C_b
\]

onde `C_g` representa a cor já composta do grupo da folha, `\alpha_g` sua opacidade efetiva incluindo o alpha interno, e `C_b` o resultado que já contém o backdrop e a área de trabalho subjacente.

Requisitos obrigatórios:

- o backdrop fullscreen deve continuar cobrindo a região da futura folha;
- o backdrop deve continuar visível quando a opacidade da folha for zero;
- alterar a opacidade da folha não pode alterar pixels do backdrop fora do resultado da folha;
- a opacidade da folha deve ser aplicada depois da composição de todos os seus descendentes que pertençam ao grupo;
- sombras e outros efeitos que ultrapassem o retângulo-base devem estar dentro dos limites isolados;
- não fazer readback de pixels para CPU;
- não alocar uma nova textura a cada frame;
- a implementação pode usar alvos reutilizáveis e recursos auxiliares conforme a API do Iced/wgpu exigir.

A estratégia da versão 2.1 — desenhar o backdrop em quatro regiões que excluem os bounds da folha e multiplicar o framebuffer de destino dentro desses bounds — fica **substituída e não é permitida** pela versão 3.0. A implementação deve usar composição isolada do grupo sempre que a opacidade pós-composição for necessária.

## 4.11 Superfície Wayland e camadas internas

A separação em camadas é interna à cena gráfica. Não exige uma superfície Wayland separada para cada camada. A preferência continua sendo uma única superfície fullscreen transparente, com as camadas compostas internamente pelo renderer Iced/wgpu.

A criação de superfícies Wayland independentes só pode ser considerada se existir requisito funcional concreto e uma justificativa técnica; não deve ser consequência automática da arquitetura em camadas.

## 4.12 Interação e prioridade de eventos

A ordem visual deve ser refletida pela política de hit-testing:

1. overlays globais visíveis e interativos têm prioridade sobre as camadas abaixo;
2. uma pasta aberta recebe eventos nas regiões que cobre;
3. o conteúdo principal recebe eventos nas regiões não cobertas pela pasta;
4. a folha recebe eventos nas regiões de sua superfície que não pertençam a um descendente interativo;
5. o backdrop recebe cliques fora das regiões superiores quando o fechamento por clique estiver habilitado.

Uma camada visualmente acima não pode permitir que cliques atravessem para itens inferiores, exceto quando declarar explicitamente uma região transparente a eventos. A captura exclusiva de teclado continua sendo controlada pelo backend/layer-shell, não pela opacidade visual.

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

As animações são propriedades temporais aplicadas a camadas, componentes ou grupos. **Uma animação não é uma camada visual** e não deve ser confundida com a árvore de composição. O sistema de animação calcula valores; o compositor aplica esses valores às camadas correspondentes.

## 6.1 Princípio de temporização e independência

- As animações DEVEM usar tempo decorrido real (`Instant` ou mecanismo equivalente), não contagem fixa de quadros.
- Devem acompanhar o ciclo de frames do Iced/compositor.
- A duração deve permanecer consistente em monitores de 60, 120, 144 Hz ou outras taxas suportadas.
- Não usar `sleep`, temporizadores bloqueantes nem loops ocupados para animar.
- Cada animação deve identificar explicitamente a camada/componente ou grupo-alvo e a propriedade animada.
- Uma animação não deve modificar o progresso de outra, salvo quando uma sequência ou dependência temporal for declarada explicitamente.
- O mesmo relógio monotônico pode alimentar várias trilhas independentes; compartilhar o relógio não significa compartilhar progresso, duração, curva ou valor.
- A arquitetura deve admitir animações simultâneas, atrasadas, sequenciais e reversíveis, sem obrigar todas as camadas a iniciar ou terminar juntas.

### Propriedades animáveis

O sistema deve permitir trilhas para propriedades como opacidade, posição, escala, dimensões, blur/intensidade de efeito e outras propriedades interpoláveis que venham a ser aprovadas. Nem toda camada precisa expor todas as propriedades.

Uma camada filha recebe as transformações herdadas de seus grupos ancestrais e pode aplicar transformações locais adicionais. A ordem de composição das transformações deve ser definida e testada de maneira determinística. A opacidade local e a opacidade de grupo devem seguir a semântica da seção 2.3 e da seção 4.10.

### Animações de grupo e de filhos

O sistema DEVE suportar ambos os casos:

- **animação de grupo:** afeta o resultado combinado do grupo, por exemplo a entrada padrão de `SheetAssemblyGroup`;
- **animação local:** afeta somente uma camada descendente, por exemplo o título ou a apresentação.

As duas podem coexistir. O efeito final deve resultar da composição previsível entre propriedades herdadas e locais, e não de alterações imperativas ou duplicadas nos widgets.

## 6.2 BackdropLayer

- A animação do backdrop começa em `t = 0`.
- Deve fazer fade de transparência zero até a opacidade configurada.
- Duração padrão: `750 ms`.
- Sua curva, duração e opacidade são independentes da folha e das demais camadas.
- O backdrop deve completar seu fade em toda a saída, inclusive sob a área onde a folha será apresentada.

## 6.3 SheetAssemblyGroup — crescimento e posição

- A entrada padrão da folha começa aproximadamente **250 ms depois** do início da animação do backdrop.
- Duração padrão do crescimento: `500 ms`.
- Escala inicial: `85%` do tamanho final.
- Escala final: `100%`.
- Curva padrão de escala e posição: `[0.85, 0.09, 0.15, 0.91]`.
- A escala horizontal e vertical deve evoluir proporcionalmente, sem deformar o painel.

O grupo afeta a superfície e o conteúdo da folha. Isso é uma animação de grupo deliberada para a entrada padrão, não uma dependência estrutural que impeça animações locais em título, pesquisa, seletor ou apresentação.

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

## 6.5 Opacidade pós-composição do SheetAssemblyGroup

A superfície, o conteúdo, as bordas, o brilho e as sombras que pertencem a `SheetAssemblyGroup` DEVEM receber uma única opacidade de grupo, aplicada depois que todos esses elementos tiverem sido desenhados e compostos entre si.

- Os descendentes devem ser desenhados com suas opacidades visuais locais normais; não animar individualmente o alpha de textos, ícones, controles ou superfícies para simular o fade de grupo.
- A opacidade configurada em `[sheet].opacity` continua sendo a opacidade visual final da superfície. O multiplicador de entrada do grupo chega a `1.0` e não substitui esse valor.
- Na animação padrão, o progresso da opacidade do grupo começa em `0.0` quando a entrada da folha começa e chega a `1.0` ao final.
- Por compatibilidade com a experiência aprovada na versão 2.1, a trilha padrão de opacidade usa exatamente o mesmo progresso e a mesma curva Bézier de `sheet_scale`; não existe um segundo fade independente na configuração padrão.
- A arquitetura 3.0 permite, futuramente, curvas locais independentes nos descendentes e outros grupos, sem quebrar a trilha padrão de entrada da folha.
- A opacidade do grupo deve ser aplicada a um resultado isolado e transparente, conforme a seção 4.10. O backdrop nunca pode estar dentro desse resultado isolado.
- A textura intermediária pode ser reutilizada e deve cobrir a folha e todos os efeitos que ultrapassem seus limites-base.
- A operação não deve fazer I/O, readback de pixels para CPU nem alocação de textura por frame.
- `opaque()` do Iced pode continuar sendo usado para capturar eventos do mouse; não é mecanismo de opacidade visual.

O mecanismo da versão 2.1 que multiplicava os pixels do framebuffer de destino nos bounds da folha está substituído. A versão 3.0 exige a semântica de grupo isolado, para que o backdrop permaneça visível por baixo durante todo o fade.

## 6.6 HeaderLayer e PresentationLayer

`HeaderLayer` e `PresentationLayer` DEVEM poder ter animações locais independentes, como fade, deslocamento, escala ou entrada escalonada. Título, subtítulo, pesquisa e seletor podem receber trilhas separadas se isso for desejado.

A versão 3.0 não aprova timings, curvas ou sequências específicas para esses elementos. Enquanto não houver decisão de UX, eles apenas participam da animação de entrada herdada de `SheetAssemblyGroup`, sem uma animação local adicional obrigatória.

A troca entre Ícones, Cartões, Lista e Configurações pode futuramente ter transição própria, mas a animação da troca de modo não deve reiniciar o backdrop nem a animação de entrada da folha.

## 6.7 FolderOverlayGroup e overlays futuros

A abertura e o fechamento de uma pasta devem usar trilhas próprias, independentes das animações já concluídas do backdrop e da folha. Abrir uma pasta não deve reiniciar o fade do backdrop, o crescimento da folha ou a opacidade de entrada do grupo principal.

A arquitetura deve permitir animar a superfície da pasta e seu conteúdo como um grupo, além de aplicar animações locais a elementos internos. Menus, previews, tooltips, diálogos e notificações também poderão ter trilhas independentes.

Os valores, curvas, duração e sequência de abertura/fechamento de pastas e desses overlays permanecem **A DEFINIR**. Não inventar valores padrão nem considerar essas animações implementadas.

## 6.8 Valores e curvas configuráveis

A configuração deve permitir definir uma curva Bézier cúbica independente para cada propriedade animada. As curvas atualmente aprovadas são:

- `backdrop_fade`: opacidade do backdrop;
- `sheet_scale`: escala de `SheetAssemblyGroup`;
- `sheet_position`: deslocamento/assentamento vertical de `SheetAssemblyGroup`.

Cada curva é uma lista de quatro números no formato `[x1, y1, x2, y2]`, correspondentes aos dois pontos de controle da curva cúbica CSS. Os valores `x1` e `x2` DEVEM estar entre `0.0` e `1.0`; `y1` e `y2` PODEM sair do intervalo `0.0..1.0` para produzir overshoot, mas nesta versão DEVEM permanecer entre `-2.0` e `2.0` para limitar resultados extremos.

O programa DEVE implementar uma função genérica de cubic Bézier e calcular `y` para o tempo normalizado `x`, invertendo o componente `x` para encontrar o parâmetro da curva. A avaliação deve ser determinística e suficientemente precisa para animação em tempo real.

Curvas padrão:

- `backdrop_fade = [0.215, 0.61, 0.355, 1.0]`;
- `sheet_scale = [0.85, 0.09, 0.15, 0.91]`;
- `sheet_position = [0.85, 0.09, 0.15, 0.91]`.

O usuário deve poder copiar os quatro valores de um editor de curvas e alterar qualquer propriedade animada sem modificar o código Rust. Editor sugerido: [Easing Wizard](https://easingwizard.com/).

A configuração deve continuar permitindo alterar:

- duração do fade do backdrop;
- atraso antes da entrada da folha;
- duração do crescimento;
- escala inicial;
- escala em que começa o assentamento/centralização;
- deslocamento vertical inicial em percentual.

O schema deve ser extensível para curvas e parâmetros nomeados por camada/componente/grupo. Essa extensibilidade não obriga a implementar imediatamente uma chave TOML para cada possível propriedade. A forma final de `[animation.layers.*]` ou estrutura equivalente pode ser definida durante a implementação, preservando compatibilidade com as chaves atuais.

## 6.9 Animação de fechamento

O comportamento exato de fechamento animado ainda está **A DEFINIR**. A abertura definida acima é obrigatória. Como padrão de UX, recomenda-se uma animação curta de saída coerente com a abertura, mas duração, direção, reversão e possibilidade de desativá-la precisam ser confirmadas antes de se tornarem requisitos rígidos.

# 7. Interface e modos de apresentação

## 7.1 Estrutura da folha e separação do conteúdo

A folha deve reservar espaço interno para:

1. `HeaderLayer`: título, texto auxiliar/subtítulo, pesquisa e seletor de modo, conforme a configuração da interface;
2. `PresentationLayer`: área rolável que apresenta a biblioteca no modo Ícones, Cartões ou Lista e as configurações no modo Configurações;
3. estados auxiliares, incluindo estado vazio e feedback de operação.

O cabeçalho é comum aos quatro modos e não pode ser duplicado dentro dos renderers de apresentação. O título pertence ao cabeçalho, não ao renderer de ícones, cartões, lista ou configurações. O cabeçalho e a apresentação são componentes/camadas lógicas distintas e podem receber animações locais próprias.

A troca entre modos deve substituir somente o renderer ativo de `PresentationLayer`. Não deve recriar ou alterar o cabeçalho, a organização da biblioteca ou os dados subjacentes.

A pasta aberta é desenhada em `FolderOverlayGroup`, acima do conjunto folha/conteúdo, e não como um painel inserido dentro do fluxo rolável da apresentação principal. Os detalhes visuais e comportamentais da pasta são definidos na seção 9.

A ordem e o espaçamento internos devem ser configuráveis quando fizer sentido. O conteúdo normal deve respeitar a área útil e o padding virtual da folha; overlays explicitamente destinados a ultrapassar seus limites devem ser compostos em seus próprios grupos.

## 7.2 Modos obrigatórios

O usuário deve poder alternar entre as seguintes formas de apresentação:

- **Ícones (`icons`):** grade de ícones, mais próxima do Launchpad.
- **Cartões (`cards`):** cartões com ícone, nome e metadados resumidos.
- **Lista (`list`):** linhas compactas com ícone e detalhes.
- **Configurações (`settings`):** entradas de configuração (ícone, título, descrição e valor), independentes da biblioteca pesquisável. O layout é apresentado como **grade de cartões com duas colunas** (mesma estrutura do layout Cartões: cartões agrupados em linhas de `columns` cartões, bloco total centralizado na largura disponível), e não como linhas de largura total ao estilo Lista; o cartão do tema mantém o botão interativo day/night. A largura do cartão **não** é independente do conteúdo nem fixa: é derivada em runtime como **metade da largura de conteúdo disponível** (dois cartões + um `column_spacing`). Se essa metade ficar **menor que o mínimo físico** `min_card_width_inches` (em polegadas da largura real da tela, lido do EDID do kernel — independente do compositor; ver seção 11.5), a grade se **realinha para uma única coluna** com um cartão por linha em largura total. Em cada cartão, o rótulo que contém o **valor do parâmetro** (fundo azul `value_chip_color`, texto branco — o botão dia/noite no cartão do tema) é **ancorado à direita do cartão**: o espaço restante entre o texto e o rótulo é absorvido por um espaçador flexível (`grow`), e o rótulo fica sempre dentro da caixa de conteúdo do cartão, respeitando todos os valores de padding/borda do cartão — nunca sobre a borda nem fora do cartão. O mínimo é medido no espaço de pixels lógicos da saída (a escala do compositor já está embutida), portanto “3 polegadas” correspondem a 3 polegadas físicas reais em qualquer DPI/escala. **Sem dados do monitor** (o kernel não reporta tamanho físico — sem EDID válido ou sysfs ilegível), o limite de colapso passa a ser `min_card_width_fallback_fraction` **da largura lógica da tela** (padrão `0.10` = 10% da tela): o cartão de duas colunas colapsa para uma coluna única em largura total quando essa metade ficar abaixo desse valor; `0` desativa o limite de contingência (a grade nunca colapsa).

O modo padrão inicial é `icons`.

A troca de modo não deve alterar a organização subjacente nem os dados da biblioteca.

O `ViewModeSwitch` exibe um ícone por layout (glifo da fonte de interface ou SVG/texture atlas futuro), em vez do nome do layout; os rótulos textuais configuráveis do seletor passam a alimentar o subtítulo do cabeçalho, que deve corresponder ao rótulo do layout ativo. O modo ativo é destacado pela **pílula azul de seleção** (`active_background_color`, opacidade `active_background_opacity`) combinada com a **inversão da cor do ícone**: o glifo do seletor ativo é pintado na cor da folha em vez da cor primária do texto. Os demais estados do seletor continuam definidos em `[ui.mode_switch]`.

O ícone do modo **Cartões** não é um glifo único: é desenhado como **exatamente dois retângulos arredondados empilhados verticalmente** (um cartão sobre o outro), para comunicar "cartões" (plural) em vez de um único retângulo; a pilha de três cartões foi avaliada e rejeitada por legibilidade. A pilha deve ser **centralizada no eixo vertical** dentro da caixa do ícone (não ancorada no topo), mantendo os cartões centralizados horizontalmente. Os ícones de **Ícones, Cartões e Lista** são desenhados por primitivas (não por glifos de texto): glifos textuais têm métricas de fonte (ascensão/descendência, extensão de tinta por glifo) que fazem cada ícone ocupar uma extensão óptica diferente dentro do mesmo botão, com padding e centralização imperfeitos. Primitivas são monocromáticas, independentes de fonte e sem folga de métricas. O ícone de **Configurações** mantém o **glifo de engrenagem** (⚙, `U+2699`) previamente aprovado pelo usuário; o desenho por primitivas (círculo com quatro dentes) foi avaliado e rejeitado. O glifo é ampliado em **1,45× (≈45%)** em relação ao tamanho original dentro da caixa do botão para acompanhar opticamente os três ícones por primitivas, e é renderizado envolto em um contêiner quadrado com `.center()` que cresce junto com o glifo — a caixa de métricas da fonte é centralizada nos dois eixos, deixando o glifo perfeitamente centralizado dentro do cartão fixo, como os três ícones por primitivas.

Os quatro ícones do `ViewModeSwitch` têm **caixa de conteúdo idêntica**: cada ícone desenhado preenche **exatamente** a caixa quadrada `icon_box × icon_box` (`icon_box = icon_font_size`) nos dois eixos, e está **perfeitamente centralizado** no botão (`button_side = icon_box + 2 × padding_vertical`). Consequência: os quatro botões têm **sempre a mesma borda/padding** — nenhum ícone parece mais apertado ou mais solto que os outros — independentemente do desenho. Desenhos de referência: **Ícones** = grade 2×2 de quadrados arredondados; **Cartões** = dois cartões empilhados; **Lista** = três barras horizontais de largura total; **Configurações** = glifo de engrenagem ⚙ (`U+2699`).

Ao passar o cursor (hover) sobre o ícone de um layout, o `ViewModeSwitch` deve exibir um **tooltip (balão) com o nome desse layout**, usando os rótulos configuráveis de `[ui.mode_switch]` (`label_icons`, `label_cards`, `label_list`, `label_settings`). O balão é desenhado acima do botão quando há espaço disponível, invertendo para baixo caso contrário.

O acabamento visual das superfícies de apresentação segue o estilo do **LaunchOS** (referência visual do usuário, mantendo Rust + Rune + Wayland + XDG): cada **tile de ícone** é um quadrado arredondado (squircle) preenchido por um **gradiente vertical** — topo mais claro derivado da cor do aplicativo, base na cor do aplicativo — com uma **sombra suave** por baixo e um **realce de hover** sutil, dando a profundidade de um ícone de aplicativo real (macOS/LaunchOS). O gradiente é derivado da cor do próprio aplicativo (`tile_gradient` em `src/ui.rs`), portanto **não requer chaves de configuração adicionais**. As superfícies de **cartões, linhas de lista e cartões de configurações** recebem uma **sombra suave** correspondente (`tile_shadow`) que as eleva da folha (profundidade de vidro LaunchOS). O layout **Ícones** usa o tratamento completo do LaunchOS (tile com gradiente + sombra + hover + rótulo abaixo); **Cartões, Lista e Configurações** são inspirados no LaunchOS mas **mantêm suas características estruturais** (cartões com texto, linhas de lista compactas, cartões de configurações com chip de valor). O **backdrop passa ao scrim escuro ~30% do LaunchOS (seção 7.8); a folha/foreground permanece inalterada**. A **barra de pesquisa** é uma pílula de vidro ao estilo LaunchOS (lupa à esquerda, campo de uma linha e botão circular «…» à direita que abre Configurações — seção 7.6); os **rótulos da grade** são peso normal (400), em uma linha, com reticências quando o nome excede a largura do tile e com **sombra sutil**; os **pontos de paginação** mostram a página ativa em cor sólida e as demais esvaecidas, na cor de texto do tema. O **símbolo no centro do tile mede 50% da altura do ícone** (`tile_glyph_size = ícone / 2`) e é **perfeitamente centralizado nos dois eixos** dentro do tile (o glifo fica dentro de uma caixa quadrada que cresce com ele e é centrada no tile (a mesma regra do engrenaje aprovado de Configurações), de modo que o centrado vem da geometria da caixa e não da largura do glifo — um `Text` sem `align` não ocupa a largura da célula); não há chave de configuração para esse tamanho. O **raio do tile é proporcional ao tamanho do ícone** (`tile_corner_radius = ícone × 0.23`) e o tile **não tem moldura** — os ícones da referência não têm borda, a profundidade vem do gradiente e da sombra; o **indicador de páginas** segue a geometria da referência (ponto ~9,5px, passo ~25,5px, cápsula ~72×26) escalada pela regra 4K; e **as medidas absolutas da barra de pesquisa escalam linearmente com a largura da saída** (`f(base) = base × largura/1920`), mantendo a pílula coerente em qualquer resolução (`LAUNCHOS_UI_REFERENCE_4K.md`). A **família de fontes de toda a interface é a Inter Variable** (instalada no sistema; a pedido do usuário) — todos os estilos de texto fixam `Family::Named("Inter Variable")` e os slots de família do `AppSpec` (hospedeiro do overlay e fallback em janela) passam a `("Inter Variable", "ui-monospace")`, cobrindo também os textos desenhados pelo host (tooltips e placeholder); **política de peso: todos os rótulos usam o peso normal (400); nenhum peso ≥ 500 existe na interface**. O **tamanho dos rótulos é UNA e ancorada na grade de ícones** (SPEC 3.50): a proporção de base é **3/16 × ícone** (`LABEL_FACTOR = 0,1875`, piso 10 px), que produz **24 px no ícone de referência 128**; **cada layout é ancorado no seu próprio tamanho de ícone padrão** — 128 (Ícones), 96 (Cartões), 80 (Lista) e 80 (Configurações) — de modo que o rótulo principal vale `24 × ícone / ícone padrão do layout` e **todos os layouts exibem 24 px no estado padrão**, com a fonte **escalando linearmente com o ícone exatamente como na grade de Ícones** (o dobro do ícone dobra a fonte); o texto secundário (descrição/categoria dos cartões e das linhas) vale **~3/4 do rótulo principal, arredondado ao inteiro recomendado mais próximo** (escada par 8/10/12/14/16/18/20/22/24…, a escala MDN/Material estendida proporcionalmente; piso 8 — nunca um tamanho fracionário) e o chip de valor de Configurações usa o tamanho do título; não há chaves de configuração para as fontes (`title_font_size`, `description_font_size`, `category_font_size` e `value_font_size` aposentadas; `proportional_font_sizes(icon_size, âncora)` em `src/ui.rs`, com as âncoras em `src/config.rs` e um teste que as mantém sincronizadas com os defaults embutidos).

O **tile sob o cursor** (UI-02 da referência) ganha um gesto de "erguer-se": uma **ampliação sutil (~5%)** do ícone e do glifo, com a **sombra mais profunda e deslocada** que acompanha o aumento, enquanto os demais tiles permanecem no tamanho base; o realce de hover (`tile_hover`) continua aplicado. O rastreamento do ponteiro (`on_hover_change`) cobre o tile inteiro (ícone + rótulo) e o destaque é descartado quando a página, o layout ou o estilo de grade mudam, de modo que nenhum realce sobrevive ao tile que ooriginou. Os **pontos de paginação** (UI-04) revelam, quando o cursor passa sobre eles, uma **cápsula de vidro** totalmente arredondada com os materiais da barra de pesquisa (`[ui.search]`): a cápsula tem layout constante (limites de hover estáveis) e só é pintada sob hover, aparecendo e desaparecendo sem deslocar os pontos.

A **distribuição da grade de aplicativos** do layout Ícones segue o LaunchOS: os itens são organizados numa **grade fixa de `columns` × `rows` células**, com o **tamanho do ícone definido pelo cartão de tamanho de ícone do layout Configurações** (cujo ciclo segue os intervalos padrão Auto + 32–256, passo 16 — seção 11.6): quando `icon_size` é positivo ele é **autoritativo** — o ícone é renderizado exatamente no tamanho escolhido e a contagem de colunas se reduz para que o bloco caiba na largura utilizável, de modo que a grade se realinha em torno do tamanho escolhido sem jamais extrapolar a folha; **`0` seleciona o tamanho automático** — o bloco segue as proporções da referência (`docs/LAUNCHOS_UI_REFERENCE.md` / `_4K.md`), preenchendo a largura utilizável (`columns × PITCH_H_FACTOR`) e mantendo todas as colunas configuradas; em modo `pages` o tamanho é adicionalmente limitado pela altura da página (`rows × PITCH_V_FACTOR` + reserva do indicador), garantindo que a página caiba na área de apresentação; a grade é sempre centralizada horizontalmente — **e cada linha, inclusive a última (incompleta), ocupa a largura total da grade** (`colunas × pitch`), de modo que os itens se alinham a partir do início da linha e o primeiro elemento da última linha permanece na mesma coluna dos demais; a última linha nunca é centralizada (pedido do usuário); `max_grid_width` **limita a largura utilizável** quando positivo e **`0` seleciona largura automática** (a grade preenche o conteúdo disponível). O ajuste é uma função pura (`fit_icon_size`, retornando o tamanho do ícone e as colunas efetivas) com piso mínimo, testada em unidade. O **hover** do tile é uma transformação **apenas de pintura** (`El::hover_scale`): layout e hit-testing mantêm o tamanho de repouso, de modo que vizinhos nunca se movem ao passar o cursor. O **estilo de transbordo** é selecionável pela chave `grid_mode`: **`scroll`** — uma única grade verticalmente rolável; **`pages`** — **páginas fixas** de `columns × rows` itens ao estilo do Launchpad, com **indicador de páginas** e navegação. Cada página em modo `pages` renderiza **apenas os itens da própria página** (o recorte `columns × rows` da lista filtrada — nunca a lista inteira); a **altura da página é ajustada à área de apresentação disponível**: o tamanho do ícone é reduzido (até um piso mínimo) para que todas as linhas da página mais o indicador de páginas caibam dentro da folha, de modo que o indicador seja sempre visível e nada ultrapasse a folha ou o monitor. A altura do cabeçalho é medida em runtime (não depende do conteúdo) e semeia uma estimativa por fontes até a primeira medição. O usuário alterna o estilo por um cartão no modo Configurações (`toggle_grid_mode`), cuja escolha é persistida no estado da sessão (`state.toml`, chave `grid_mode`; seção 11.7) e restaurada na inicialização — o estilo escolhido sobrevive à reexecução. Em modo `pages`, a **roda do mouse** navega entre páginas: um entalhe para baixo avança uma página e um entalhe para cima retorna uma, com limites na primeira e na última página (delta dentro de uma zona morta é ignorada); o **sinal do delta segue a convenção `wl_pointer` adotada pelo Rune** — rolar a roda para baixo chega como delta **negativo** e avança uma página, para cima chega positivo e retorna — mapeamento verificado ao vivo com mouse físico (2027-01-01); a contagem de páginas acompanha a lista filtrada, de modo que pesquisar estreita a navegação. Os cartões do modo Configurações continuam com a grade de duas colunas própria.

## 7.3 Valores padrão do modo Ícones

| Parâmetro | Valor |
|---|---:|
| Colunas | `7` |
| Linhas por página | `5` |
| Estilo de grade (`grid_mode`) | `scroll` (`scroll` ou `pages`) |
| Largura máxima da grade | `1200` logical px |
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
| Largura do cartão | **derivada**: `3 × ícone + 2 × padding` (não é chave; SPEC 3.49) |
| Padding | `15` logical px |
| Tamanho do ícone | `96` logical px (SPEC 3.46) |
| Raio do ícone | `15` logical px |
| Símbolo do tile | **derivado**: `50% do ícone`, centralizado (não é chave; SPEC 3.51) |
| Espaço ícone/texto | `14` logical px |
| Fonte do título | derivada: ancorada na grade de ícones — `24 px` no ícone padrão `96`, escalando linear com o ícone (SPEC 3.50) |
| Fonte da descrição | derivada: ~`3/4` do título, inteiro recomendado (SPEC 3.53) |
| Fonte da categoria | derivada: ~`3/4` do título, inteiro recomendado (SPEC 3.53) |
| Espaçamento entre textos | `5` logical px |
| Superfície | `#FFFFFF`, opacidade `0.42` |
| Borda | `#FFFFFF`, opacidade `0.78`, largura `0.5` (SPEC 3.45) |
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

A apresentação da barra segue o estilo **LaunchOS** (referência visual do usuário, mantendo Rust + Rune + Wayland + XDG): uma **pílula de vidro** totalmente arredondada (raio = metade da altura) contendo, da esquerda para a direita, uma **lupa**, o **campo de uma linha** e um **botão circular «…»** à direita que abre o layout Configurações (o menu global completo do LaunchOS é uma fase futura). O preenchimento e a borda da pílula vêm do tema (`[ui.search].background_color` / `border_color`) e o conteúdo usa as **cores de texto do tema**: texto digitado em `text_primary`, placeholder ~70% de `text_secondary`, lupa ~85% e anel do botão «…» ~35%. O vidro azul `#2C6CA5` com conteúdo branco nos dois temas foi **revertido a pedido do usuário** — voltam os materiais de vidro do tema (vidro claro no dia, vidro escuro à noite), mantendo-se a geometria da pílula, a lupa vetorial, a regra de escala 4K e as sombras. **Todas as medidas absolutas internas escalam pela regra 4K** (`f(base) = base × largura/1920`, clamp 0.5–4): fonte, paddings, raio da pílula (metade da altura), tamanho da lupa e a largura da pílula (`search_pill_width`, ~345px na referência escalada, com piso de 240px e teto na largura disponível). O placeholder é o texto literal da referência, **«Search Applications»**. O campo permanece de uma linha: o texto digitado não quebra nem extrapola a barra.

**Foco de teclado:** o campo de pesquisa é o único alvo de digitação do lançador, portanto **qualquer clique do mouse — em qualquer ponto, superfície, objeto ou botão da superfície, inclusive no backdrop e fora da folha — devolve o foco ao campo**. Nenhuma outra superfície pode reter o foco depois de clicada. A política é implementada por um observador de pressão de janela (`El::on_any_press` na raiz, que cobre toda a superfície e roda antes dos tratadores do próprio clique) combinado com o pedido de foco no `poll` (`Tx::focus` com a chave estável do campo, `ali-glass-search`): adiar o pedido para depois dos tratadores do clique é o que impede que um controle focável (um botão, uma lista rolada) recupere o foco em seguida; o pedido é suprimido quando o foco já está dentro do campo. Ações que fecham o lançador (Escape, segunda execução, clique no backdrop quando habilitado) permanecem inalteradas.

**Placeholder nomeia o layout ativo:** a string do placeholder é o texto configurado seguido de **traço e o nome do layout de apresentação atual** — «Search Applications - Icons» (os rótulos vêm de `[ui.mode_switch]`). A regra vale em todos os layouts, mas é o que mantém o nome do layout visível no **modo Minimalista**, em que o título do cabeçalho — que também o anunciava — não existe (pedido do usuário).

**Modo Minimalista (`[ui].minimalist`):** quando habilitado, o cabeçalho perde o título/subtítulo (canto superior esquerdo) e o `ViewModeSwitch` (canto superior direito), e a navegação de layout passa para a própria barra de pesquisa (pedido do usuário):

- **À esquerda, no lugar da lupa:** o **ícone do layout de apresentação atual**. O clique avança para o **próximo layout de apresentação** (`Icons → Cards → List → Icons`), **nunca selecionando Configurações** — esse botão não é um destino, é um ciclo. Com Configurações aberto, o botão em vez disso **volta ao layout anterior**.
- **À direita, no lugar dos «…» pontos:** a **engrenagem** de Configurações (o mesmo glifo do seletor de layouts), com **o mesmo estilo** do botão esquerdo. O clique **abre o layout Configurações** e, clicando de novo, **volta ao layout anterior**; com Configurações aberto, o botão de layout também volta ao layout anterior (comportamento idêntico ao da engrenagem).
- **Cor:** ambos os botões são **neutros** enquanto não são usados — o conteúdo do tema em vez da cor de seleção — e passam à **cor atual de texto** (preta sobre o fundo branco no tema dia, branca sobre o fundo preto no tema noite) sob o cursor. **O azul de seleção não é usado** nestes botões.
- **Tamanho e proporção:** os dois botões reservam a **mesma caixa quadrada de botão lateral** (`SEARCH_SIDE_BUTTON`, ~28px na referência) da qual a pílula passa a ter **a MESMA altura nos dois modos** — o modo normal (lupa + «…») e o Minimalista (ícone de layout + engrenagem) —, de modo que a altura da barra não muda ao alternar o modo (pedido do usuário). A **caixa do botão esquerdo tem a largura do glifo** e a altura da caixa de botão lateral (`search_side_box`): como `.center()` do Rune centraliza nos dois eixos, o glifo fica **perfeitamente centralizado no centro exato da posição da lupa do modo normal** (correção do deslocamento à direita a pedido do usuário, SPEC 3.57). O **glifo** dentro de cada botão usa **o mesmo tamanho da lupa** que substitui (`SEARCH_SIDE_ICON`, ~18px). Os ícones primitivos de layout (Ícones/Cartões/Lista) são desenhados a `tamanho ÷ FATOR_OPTICAL` (1,45) — o mesmo fator pelo qual a engrenagem é ampliada no seletor de layouts —, para que tenham **a mesma proporção visual da engrenagem** de Configurações; a engrenagem mantém o glifo no tamanho da lupa.
- **Roda do mouse sobre o ícone de layout (Minimalista):** girar a roda sobre o botão esquerdo **muda o tamanho do ícone do layout representado, como clicar no cartão correspondente no layout Configurações** (pedido do usuário): **rolar para cima aumenta** (`next_icon_size`, Auto → 32 → … → 256 → Auto) e **rolar para baixo diminui** (`prev_icon_size`, o espelho exato do ciclo). O novo valor é gravado na camada da sessão e persistido como qualquer alteração de Configurações. A convenção de eixo é a do `wl_pointer` (SPEC 7.2): rolar para cima chega como `dy` positivo, para baixo como `dy` negativo.

O layout anterior é sempre um **layout de apresentação**: o estado de sessão já não registra Configurações como último layout usado (seção 11.7), de modo que «voltar» nunca devolve ao painel de configuração.

A barra ocupa a **primeira linha do `HeaderLayer`**, **ao meio** — entre o título/subtítulo (à esquerda) e o `ViewModeSwitch` (à direita), que ficam nas extremidades da linha (pedido do usuário). As duas zonas laterais crescem igualmente e dividem o espaço restante, de modo que a pílula fica centrada na linha. O **texto interno do campo é centralizado**: tanto o conteúdo digitado quanto o placeholder são alinhados ao centro da pílula. A **lupa é um desenho vetorial** — anel da lente (arco) mais cabo diagonal com extremidades arredondadas, desenhado como primitivas (`Shape::stroke_svg` em view box 24×24) — porque a fonte de interface não garante um glifo monocromático de lupa; a implementação anterior (círculo simples com borda) foi rejeitada por não comunicar "lupa" (pedido do usuário).

**Espaçamento vertical:** o espaço entre a barra de pesquisa e os objetos que resultam da apresentação (`PresentationLayer`) é **metade do espaço entre a barra de pesquisa e o limite superior da folha** (pedido do usuário, todos os layouts). Como a pílula fica centrada verticalmente dentro da linha única do `HeaderLayer`, o espaço acima da barra é a folga superior da folha mais a sobra da linha acima da pílula; os dois termos são derivados da geometria consolidada (altura do cabeçalho medida em runtime, com estimativa por fontes no primeiro quadro), portanto o espaçamento não varia durante a animação de entrada e é o mesmo em `icons`, `cards`, `list` e `settings`. Consequentemente `layout.section_spacing` é **descontinuado/ignorado** (mantido apenas para que arquivos de configuração existentes continuem a desserializar); a área de apresentação usa o espaço restante.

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
| Título | igual à fonte da barra de pesquisa (`16` logical px na referência), escalado pela regra 4K |
| Subtítulo | `2/3` do título (`~10.67` logical px na referência), escalado pela regra 4K |
| Espaço título/subtítulo | `5` logical px |
| Espaço cabeçalho/conteúdo | `16` logical px |
| Espaço entre seções | `24` logical px |

**Tamanho padrão do título e do subtítulo (pedido do usuário):** por padrão o **título** tem exatamente o **mesmo tamanho da string dentro da barra de pesquisa** (`[ui.search].font_size`, `16` logical px na referência) e o **subtítulo** tem **`2/3` do título** (`~10.67` logical px). Ambos seguem a **mesma regra de escala 4K** da barra de pesquisa (`f(base) = base × largura/1920`, clamp 0.5–4), de modo que a igualdade título ↔ texto da pesquisa se mantém em qualquer resolução/escala. Continuam configuráveis (`[ui].heading_title_size` / `heading_subtitle_size`). O valor anterior (`29`/`14` logical px, sem escala) foi considerado incorreto e substituído.

Os textos padrão podem ser em inglês no template inicial, mas devem ser configuráveis. Uma estratégia de localização/i18n completa ainda está **A DEFINIR**.

### 7.8 Paleta padrão de vidro cinza-claro quase opaco

A paleta padrão aprovada pelo usuário usa backdrop preto em scrim escuro (~30%) e uma folha cinza-clara quase opaca. Os valores hexadecimais e alphas são defaults visuais próprios do Ali Glass, não tokens oficiais da Apple, KDE ou Cutefish. A folha usa `#e4e7eC` com opacidade `0.95`; o backdrop usa `#000000` com opacidade `0.30`, o scrim escuro ao estilo LaunchOS que escurece o desktop por trás da folha. O acabamento é harmonizado com texto grafite, superfícies brancas translúcidas, bordas claras e destaque azul. Esta paleta corresponde ao tema **day** (`theme_day.toml`); o tema **night** (`theme_night.toml`) oferece uma variante escura com vidro escuro e texto claro, mantendo as mesmas métricas de geometria.

| Elemento | Cor | Opacidade |
|---|---|---:|
| Backdrop (scrim) | `#000000` | `0.30` |
| Folha | `#e4e7eC` | `0.95` |
| Borda da folha | `#FFFFFF` | `0.72` |
| Brilho superior | `#FFFFFF` | `0.38` |
| Sombra | `#000000` | `0.014` por camada |
| Texto primário | `#25292F` | `1.0` |
| Texto secundário | `#5B6470` | `1.0` |
| Pesquisa | `#FFFFFF` | `0.52` |
| Borda da pesquisa | `#FFFFFF` | `0.82` |
| Seleção da pesquisa | `#0A84FF` | `0.24` |
| Modo ativo (pílula azul) | `#0A84FF` | `0.84` |
| Glifo do modo ativo | `#e4e7eC` (folha) | `1.0` |
| Modo inativo | `#687382` | `0.12` |
| Modo hover | `#FFFFFF` | `0.56` |
| Borda de controles | `#FFFFFF` | `0.72` |
| Borda de ícones | `#FFFFFF` | `0.68` |
| Superfícies de cartões | `#FFFFFF` | `0.42` |
| Superfícies de lista | `#FFFFFF` | `0.48` |
| Bordas de cartões/lista | `#FFFFFF` | `0.78` |

A folha com opacidade `0.95` permite pouca influência visual do wallpaper através de sua superfície base. O backdrop escurece o desktop com o scrim de ~30% de opacidade (estilo LaunchOS), sem obscurecê-lo por completo. Os elementos internos usam brancos em alpha moderado para criar separação visual sem introduzir cores concorrentes. O azul `#0A84FF` sinaliza seleção: a seleção da pesquisa e a pílula do modo ativo do seletor; o estado ativo do seletor de modo combina essa pílula azul com a inversão da cor do ícone (glifo na cor da folha em vez da cor primária do texto). O blur e a vibrancy do desktop continuam sendo responsabilidades opcionais do compositor Hyprland, não do TOML.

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
- A aparência (cores e opacidades) é extraída para temas intercambiables (`theme_day.toml`, `theme_night.toml`); ver a seção 11.6. O `config.toml` mantém o seletor `theme` e as preferências não-tema.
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
- `exclusive_zone`: inteiro. Valores positivos reservam essa quantidade de pixels para outras superfícies; `0` não declara zona; valores negativos (padrão `-1`) fazem a superfície **ignorar** as zonas exclusivas de outras superfícies, cobrindo toda a saída inclusive painéis/barras (ex.: barra do Noctalia). Valores negativos nunca podem colapsar para "nenhuma zona" (evitar lacunas na cobertura do backdrop);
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
- A opacidade de entrada de `SheetAssemblyGroup` é aplicada após a composição isolada do grupo e, por padrão, acompanha `sheet_scale`; não há chave para desativar a opacidade de grupo.
- O schema deve poder crescer para parâmetros e curvas nomeados por camada/componente/grupo. A estrutura TOML exata de trilhas futuras será definida durante a implementação, sem quebrar as chaves atuais.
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

- `default_view = "icons"` (default da sessão; a última escolha de **layout de apresentação** do usuário — `icons`, `cards` ou `list` — substitui este valor via estado de sessão, seção 11.7; o layout Configurações não atualiza esse valor);
- `minimalist = false` (**modo Minimalista**, seção 7.6): `true` esconde o título/subtítulo e o `ViewModeSwitch` do cabeçalho e move a navegação de layout para a barra de pesquisa (ícone do layout à esquerda, engrenagem à direita). Como toda chave de configuração, pode ser alterada pelo cartão do layout Configurações — o valor modificado na sessão é gravado na camada do estado atual e marcado com a cor de modificação e o lápis (seção 11.6);
- título/cabeçalho;
- subtítulo: **obsoleto/ignorado**. O subtítulo renderizado é derivado do rótulo do layout ativo (`[ui.mode_switch]`), não de uma chave `[ui].subtitle` fixa. A chave permanece no schema apenas para que arquivos de configuração existentes continuem a desserializar sem aviso.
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

- rótulos para Ícones, Cartões, Lista e Configurações (usados pelo subtítulo do cabeçalho; o seletor exibe ícones, não os rótulos);
- tamanho de fonte dos glifos do seletor (default dobrado para `36.0` a pedido do usuário);
- gap;
- tipografia;
- padding;
- raio;
- cor/opacidade da pílula azul do modo ativo (`active_background_color`/`active_background_opacity`), combinada com a inversão da cor do ícone (glifo na cor da folha em vez da cor primária do texto);
- cores/opacidades inativo e hover;
- borda.

### `[ui.icons]`

- colunas;
- espaçamentos horizontal/vertical;
- largura do tile;
- tamanho do ícone;
- raio;
- borda;
- distância entre ícone e rótulo.

O tamanho do glifo substituto **não** é chave de configuração: é `ícone / 2` (SPEC 3.51); as chaves `placeholder_glyph_size` e `glyph_scale` foram aposentadas.

A **fonte do rótulo** do ícone não é chave de configuração: é derivada da proporção `0,1875 × ícone` (3/16, seção 7.2), que produce um tamanho **inteiro para todos os presets** (6–48 px; 24 px no ícone padrão 128). A chave `label_font_size` foi **aposentada** (removida do schema; arquivos existentes com a chave continuam a carregar — a chave é descartada na carga). **Todos os layouts compartilham a mesma tipografia, ancorada nesta grade** (Cartões, Lista e Configurações — seção 7.2; SPEC 3.50): cada um exibe 24 px no seu próprio ícone padrão e escala linear com o ícone.

### `[ui.cards]`

- colunas;
- espaçamentos;
- padding (a **largura não é chave**: derivada de `3 × ícone + 2 × padding` — SPEC 3.49);
- tamanho/raio do ícone;
- (o **símbolo do tile não é chave**: `50% do ícone`, perfeitamente centralizado — SPEC 3.51; a chave `glyph_scale` foi aposentada);
- distâncias entre ícone e texto;
- (as fontes de título, descrição e categoria **não são chaves**: derivadas da tipografia ancorada na grade de ícones — 24 px no ícone padrão `96`, escalando linear com o ícone; título = rótulo principal, descrição/categoria = ~3/4 dele arredondado ao inteiro recomendado, seção 7.2);
- espaçamento interno;
- cor/opacidade da superfície;
- borda;
- raio da superfície.

### `[ui.list]`

- espaçamento entre linhas;
- padding vertical/horizontal;
- tamanho/raio do ícone;
- (o **símbolo do tile não é chave**: `50% do ícone`, perfeitamente centralizado — SPEC 3.51; a chave `placeholder_glyph_size` foi aposentada);
- (as fontes de título e categoria **não são chaves**: derivadas da tipografia ancorada na grade de ícones — 24 px no ícone padrão `80`, escalando linear com o ícone; título = rótulo principal, categoria = ~3/4 dele arredondado ao inteiro recomendado, seção 7.2);
- distâncias entre textos;
- glifo de expansão e tamanho;
- cor/opacidade da superfície;
- borda;
- raio da superfície.

### `[ui.settings]`

- número de colunas da grade (`columns`, default `2`);
- espaçamento entre colunas (`column_spacing`);
- largura fixa do cartão (`card_width`) — **DEPRECATED/ignored**: a largura do cartão é derivada em runtime (metade do conteúdo disponível); a chave é mantida apenas para configs anteriores continuarem a ser lidas;
- largura mínima física do cartão em polegadas (`min_card_width_inches`, default `3.0`): quando um cartão de duas colunas (metade do conteúdo disponível) ficaria mais estreito que este mínimo — medido no espaço de pixels lógicos da saída, com a largura física real vinda do EDID do kernel (`/sys/class/drm`, independente do compositor) — a grade colapsa para uma coluna única em largura total;
- limite de contingência sem dados do monitor (`min_card_width_fallback_fraction`, default `0.10`): quando o kernel não reporta tamanho físico utilizável (sem EDID ou sysfs ilegível), o limite de colapso passa a ser esta fração da largura lógica da tela (0.10 = 10% da tela); `0` desativa o limite e a grade nunca colapsa;
- espaçamento entre linhas;
- padding vertical/horizontal;
- tamanho/raio do ícone;
- (o **símbolo do cartão não é chave**: `50% do ícone`, perfeitamente centralizado — SPEC 3.51; a chave `glyph_size` foi aposentada);
- (as fontes de título, descrição e valor **não são chaves**: derivadas da tipografia ancorada na grade de ícones — 24 px no ícone padrão `80`, escalando linear com o ícone; título = rótulo principal, descrição = ~3/4 dele arredondado ao inteiro recomendado, chip de valor = tamanho do título, seção 7.2);
- distâncias entre textos e entre ícone e texto;
- cor/opacidade da superfície;
- borda;
- raio da superfície.

## 11.6 Arquivos de configuração e pilha de três camadas (default / usuário / atual)

A configuração do lançador é uma **pilha de três camadas**, carregada uma vez na inicialização e mesclada em memória (a leitura do TOML nunca acontece por frame):

1. **Default (embutido):** `config/default.toml` e os temas embutidos no executável. Carregados primeiro, como baseline; preenchem toda chave que as camadas superiores não definam.
2. **Usuário:** `$XDG_CONFIG_HOME/ali-glass/` (fallback `~/.config/ali-glass/`), criado na primeira execução. O usuário pode editá-lo livremente; tem **precedência sobre o default**. A camada é semeada com **exemplos comentados** do que é possível modificar — nenhuma chave habilitada —, pois o programa já resolve toda opção a partir do default embutido; o arquivo documenta as chaves (incluindo o seletor `theme`) sem ativar nada.
3. **Sessão atual (current):** `$XDG_STATE_HOME/ali-glass/` (fallback `~/.local/state/ali-glass/`; XDG Base Directory Specification — `XDG_STATE_HOME` guarda arquivos de estado específicos do usuário que sobrevivem entre invocações). O layout Configurações grava aqui as opções alteradas durante a sessão; tem **precedência sobre a camada do usuário**. A camada contém **apenas a diferença** em relação à camada do usuário (o padrão embutido somado às modificações do próprio usuário em `.config`) — nunca uma cópia exaustiva, que seria duplicação desnecessária. Ela é semeada com stubs vazios e, a cada carga, chaves cujos valores já coincidem com os resolvidos pela camada do usuário são removidas do arquivo (o que também migra arquivos exaustivos gravados por versões anteriores de volta ao mínimo).

- **Conteúdo de cada camada (política da versão 3.37):** as três camadas mantêm os **mesmos três arquivos** — `config.toml`, `theme_day.toml` e `theme_night.toml` (`src/layers.rs`, `LAYER_FILES`) —, mas o conteúdo de cada arquivo segue a política da camada: **default** = os valores embutidos no executável; **usuário** = exemplos comentados (nenhuma chave habilitada, semeada sem sobrescrever); **atual** = somente as chaves diferentes da camada do usuário (stubs vazios na semeadura, podados a cada carga e a cada `record_current`). O semeamento nunca sobrescreve um arquivo existente e usa permissões privadas (diretório `0700`, arquivo `0600`); gravações atômicas (temp + rename), preservando o comentário-cabeçalho de cada camada.
- **Ordem de mesclagem na carga** (cada uma sobrescreve a anterior): default embutido → tema embutido → `config.toml` do usuário → arquivo de tema do usuário → `config.toml` da sessão atual → arquivo de tema da sessão atual.
- **Opções alteradas na sessão:** quando uma opção do layout Configurações muda, o valor é gravado na camada da sessão atual (`record_current`) e passa a valer imediatamente. No layout Configurações, uma opção cuja camada da sessão atual difere do valor resolvido da camada do usuário é marcada com uma **cor distinta de modificação** (um chip âmbar, em vez do azul padrão do valor). **À esquerda do rótulo de valor**, um **símbolo de gravação (lápis)** persiste aquela opção no `config.toml` do usuário (`save_setting_to_user`): o valor da sessão torna-se o default do usuário e a sobreposição temporária da camada da sessão atual é removida, fazendo o marcador de modificação desaparecer. O rótulo de valor é sempre o elemento mais à direita do cartão — **o argumento não se move** quando o marcador aparece ou desaparece (pedido do usuário). As opções registráveis são o tema, o estilo de grade de ícones e o tamanho de ícone de cada layout (`icons`, `cards`, `list`, `settings`). O ciclo de tamanho de ícone de cada cartão segue os intervalos padrão **Auto, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256** (passo 16; Auto primeiro e, do último preset, volta para Auto).

### 11.6.1 Arquivos de tema (day/night)

A aparência do lançador — cores e opacidades do backdrop, da folha, das superfícies, das bordas, dos textos e dos controles — é organizada em **temas** intercambiáveis, separados das preferências de comportamento e geometria.

- O `config.toml` guarda o **seletor de tema** (`theme = "day"` ou `"night"`) e as configurações não-tema (backend, camada, layout, animação e métricas de UI).
- Cada tema vive em um arquivo próprio na mesma pasta de configuração: `theme_day.toml` e `theme_night.toml`. Eles contêm **apenas** chaves de tema (`[background]`, `[sheet]`, `[colors]` e as cores/opacidades de `[ui.*]`).
- O projeto mantém temas embutidos no executável (`config/theme_day.toml` e `config/theme_night.toml`) e os semeia na pasta do usuário na primeira execução como **exemplos comentados** (nenhuma chave habilitada — o valor resolvido já vem do tema embutido correspondente), sem sobrescrever arquivos existentes.
- Na carga, o tema escolhido é mesclado sobre `config.toml`; chaves explícitas do usuário têm precedência sobre o tema. Um tema pode ser customizado editando o arquivo correspondente ou criando `theme_<nome>.toml` na pasta de configuração.
- `theme` deve nomear um tema conhecido (`day` ou `night`) ou um arquivo `theme_<nome>.toml` existente; caso contrário a carga aborta com diagnóstico claro. A escolha do tema é feita uma vez na inicialização, como o restante da configuração.
- O modo Configurações (`settings`) oferece um **botão interativo de tema** que alterna entre "day" e "night" em tempo de execução. Ao clicar, o programa recarrega o arquivo `config.toml` com a sobreposição do tema oposto, atualiza o estado em memória e todos os cores e opacidades da interface mudam imediatamente. A escolha do tema por este botão é persistida no estado de sessão (`state.toml`, seção 11.7) e passa a valer na próxima inicialização; o valor `theme` no `config.toml` permanece inalterado e serve de default quando não há estado de sessão.
- A geometria (tamanhos, espaçamentos, colunas, raios, larguras de borda) permanece no `config.toml` e é compartilhada entre todos os temas.

## 11.7 Estado da interface (XDG_STATE_HOME)

O lançador deve persistir as escolhas de interface que fazem sentido carregar para a próxima sessão — hoje: **o último layout de apresentação aberto** (`icons`, `cards` ou `list`), **o tema ativo** (`day` ou `night`) e **o estilo de grade de ícones** (`scroll` ou `pages`) — separadas das preferências estáticas do `config.toml`. Esta seção materializa a decisão pendente nº 10 da seção 17 (persistência do modo de visualização).

O layout **Configurações (`settings`) não vale como último layout usado**: ele não apresenta programas, é um painel de configuração. Somente os layouts de apresentação (`icons`, `cards`, `list`) atualizam `last_view_mode`. Consequências: abrir Configurações não sobrescreve o último layout de apresentação gravado; um estado gravado sem layout de apresentação algum omite a chave `last_view_mode` (o `default_view` do `config.toml` permanece em vigor); e um `state.toml` gravado por uma build anterior que tenha registrado `settings` é ignorado na carga (a chave é tratada como inválida).

- **Local (XDG Base Directory Specification):** `$XDG_STATE_HOME/ali-glass/state.toml`; quando `XDG_STATE_HOME` não estiver definido ou não for um caminho absoluto, `~/.local/state/ali-glass/state.toml`. O estado **não** vive na pasta de configuração: `XDG_STATE_HOME` é o diretório designado pela especificação para arquivos de estado que precisam sobreviver entre invocações do aplicativo (exemplos da especificação: histórico do aplicativo, arquivos usados recentemente, estados salvos). `XDG_RUNTIME_DIR` não serve: ele é por sessão de login e pode ser limpo entre logins.
- **Schema:** `schema_version = 1` e uma tabela `[interface]` com `last_view_mode`, `active_theme` e `grid_mode` (strings opcionais). Cada chave é opcional: uma chave ausente significa "sem estado de sessão para esta escolha" e o valor da configuração permanece. `last_view_mode` só aceita `icons`, `cards` ou `list` — um valor `settings` (legado de build anterior) é ignorado na carga; `grid_mode` só aceita `scroll` ou `pages` — um valor inválido é ignorado e `ui.icons.grid_mode` do `config.toml` permanece. Campos desconhecidos e `schema_version` estrangeiro tornam o arquivo inteiro inutilizado (carga silenciosa). O schema deve crescer com novas tabelas por domínio — a organização da biblioteca, por exemplo, permanece no arquivo de dados previsto na seção 10.1, não aqui. Um `state.toml` gravado por uma build anterior sem `grid_mode` continua válido: a chave ausente simplesmente não sobrescreve a configuração.
- **Precedência na inicialização:** defaults embutidos < tema < `config.toml` < `state.toml` (apenas para as chaves de estado). Um `state.toml` ausente, ilegível, com schema estrangeiro ou com valores inválidos é ignorado: o estado é não essencial e o lançador deve iniciar a partir da configuração.
- **Gravação:** atômica (arquivo temporário no mesmo diretório + rename), diretório `0700` e arquivo `0600` (mesma política da seção 11.3). Gravar apenas em eventos dirigidos pelo usuário (troca de layout, troca de tema) — nunca por quadro nem durante a animação. Falha de gravação é diagnosticada no stderr, nunca fatal.
- **Persistência pelo botão de tema:** o botão de tema do modo Configurações passa a persistir a escolha (a seção 11.6 anterior registrava que a escolha não era persistida; a persistência em `state.toml` foi aprovada pelo usuário). O valor `theme` do `config.toml` continua sendo o default quando não há estado de sessão.
- **Persistência do estilo de grade:** o cartão do modo Configurações que alterna `scroll`/`pages` (`toggle_grid_mode`) persiste a escolha (`grid_mode`), que substitui `ui.icons.grid_mode` do `config.toml` na inicialização; em modo `pages` a roda do mouse navega entre páginas (seção 7.2).
- **O que NÃO é persistido:** o texto da barra de pesquisa é efêmero por sessão; escolhas que não atravessam sessões não pertencem a este arquivo.

---

## 11.8 Desempenho da configuração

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

# 12. Arquitetura de software desejada

A estrutura exata pode evoluir, mas as responsabilidades devem permanecer separadas e refletir a arquitetura de camadas. Uma organização de referência:

```text
ali-glass/
├── Cargo.toml
├── Cargo.lock
├── config/
│   └── default.toml
├── docs/
│   ├── ALI_GLASS_SPEC.md
│   ├── NN_PROJECT_STATUS.md
│   └── design-decisions.md
└── src/
    ├── main.rs                 # inicialização e escolha de backend
    ├── config.rs               # TOML, defaults, validação e XDG
    ├── state.rs                # estado da interface da sessão (XDG_STATE_HOME)
    ├── animation.rs            # relógio e sistema de trilhas temporais
    ├── easing.rs               # avaliação genérica de curvas Bézier cúbicas
    ├── geometry.rs             # geometria, coordenadas e transformações
    ├── scene.rs                # raiz da cena e composição das camadas
    ├── layers/                 # camadas lógicas e grupos visuais
    │   ├── backdrop.rs
    │   ├── sheet.rs
    │   ├── content.rs
    │   ├── folder.rs
    │   └── overlays.rs
    ├── compositor.rs           # ordem, alvos GPU e composição de grupos
    ├── opacity.rs              # utilitários/primitivas de opacidade se necessários
    ├── ui.rs                   # widgets e integração com as camadas
    ├── apps/                   # descoberta, modelo, ícones e lançamento
    ├── library/                # pastas, ordenação e persistência
    └── search/                 # indexação e busca
```

Essa árvore é uma organização de referência, não uma exigência de criar exatamente esses arquivos ou diretórios. O código deve manter os limites de responsabilidade mesmo que os módulos tenham outros nomes. `apps`, `library` e `search` representam a separação desejada para a implementação completa; não indicam que esses módulos já existam.

### Responsabilidades

- `main.rs`: ler configuração, selecionar backend, iniciar a aplicação e tratar fallback.
- `config.rs`: localizar, carregar, mesclar, validar e expor configuração.
- `state.rs`: carregar, validar e gravar o estado da interface da sessão (último layout e tema ativo) em `XDG_STATE_HOME`.
- `animation.rs`: relógio monotônico, trilhas por propriedade/alvo, atrasos, sequências e cálculo de progresso.
- `easing.rs`: função genérica de cubic Bézier, sem dependência externa.
- `geometry.rs`: dimensões finais, sistemas de coordenadas, âncoras, transforms e geometria da folha.
- `scene.rs`: árvore da cena, grupos, registro das camadas e estado visual da cena.
- `layers/`: implementação de `BackdropLayer`, `SheetSurfaceLayer`, `ContentLayer`, `FolderOverlayGroup` e tipos futuros de overlay.
- `compositor.rs`: z-order, regras de herança, hit-testing visual quando apropriado, seleção/reutilização de alvos intermediários e composição GPU.
- `opacity.rs`: utilitários ou primitives de opacidade necessários à composição isolada; não deve multiplicar o framebuffer de destino sob a folha.
- `ui.rs`: widgets de interface, cabeçalho, controles e renderers Ícones/Cartões/Lista/Configurações conectados às camadas correspondentes.
- `apps/`: descobrir e representar aplicativos, resolver ícones e iniciar processos via APIs apropriadas.
- `library/`: grupos/pastas, ordenação e persistência das escolhas do usuário.
- `search/`: pesquisa incremental e índice de metadados.

A arquitetura NÃO deve concentrar o z-order e a lógica de efeitos implicitamente em um único `Column`, `Stack` ou sequência de widgets. A árvore de camadas e a ordem de composição devem ser identificáveis e testáveis.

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
- Não criar uma textura por camada lógica automaticamente; isolar apenas grupos que precisem de efeitos pós-composição.
- Reutilizar alvos GPU intermediários e evitar alocações/desalocações por frame.
- Dimensionar alvos intermediários para incluir sombras, glow e demais expansões visuais do grupo.
- Evitar renderizações redundantes de camadas estáticas quando a infraestrutura do renderer permitir.

## 13.2 Animações

- Usar o relógio monotônico e timestamps de frame.
- Não depender de FPS fixo para calcular posição/escala.
- Não usar loops de busy-wait.
- Não bloquear a thread da UI com operações de disco, descoberta de aplicativos ou decodificação pesada.
- Trilhas de camadas independentes devem compartilhar o relógio quando conveniente, sem forçar invalidação ou atualização de elementos que não mudaram.
- A composição de grupo deve ocorrer na GPU e sem readback de pixels para a CPU.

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

- [ ] Fundo cobre integralmente a saída, independentemente da geometria da folha.
- [ ] A região onde a folha aparecerá já contém o backdrop antes do início da folha.
- [ ] Folha final centralizada.
- [ ] Folha usa 80% da saída, respeitando o máximo 3072 × 1728 logical px.
- [ ] Em 3840 × 2160 logical px, a folha final é 3072 × 1728 logical px.
- [ ] Proporção da saída preservada.
- [ ] Padding interno de 10% em cada borda por padrão.
- [ ] Redimensionar a saída recalcula dimensões e recursos GPU dependentes de tamanho.

## 15.4 Animação

- [ ] Backdrop inicia com fade-in em `t = 0` e cobre toda a saída durante o fade.
- [ ] Backdrop termina no tempo configurado sem deixar região transparente na área futura da folha.
- [ ] Folha começa 250 ms depois do início do backdrop, usando o valor padrão configurado.
- [ ] Folha começa em 85% do tamanho final.
- [ ] Centro começa 25% da altura final abaixo do centro da tela.
- [ ] Deslocamento permanece até a folha atingir 95% do tamanho final.
- [ ] Centralização ocorre durante os últimos 5% de crescimento.
- [ ] Folha termina com escala 100% e centro exato da tela.
- [ ] Opacidade de `SheetAssemblyGroup` é aplicada uma vez após a composição isolada da superfície, conteúdo, bordas, brilho e sombras.
- [ ] O progresso padrão de opacidade do grupo acompanha continuamente a mesma curva Bézier de `sheet_scale`.
- [ ] A folha com opacidade zero deixa o backdrop integralmente visível por baixo.
- [ ] Alterar o alpha da folha não altera o alpha/cor do backdrop.
- [ ] Animações locais de camadas descendentes podem coexistir com a animação do grupo sem duplicação acidental de alpha.
- [ ] FolderOverlayGroup pode abrir/fechar com trilhas próprias sem reiniciar backdrop ou folha.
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

## 15.6 Composição por camadas

- [ ] Árvore de camadas e grupos possui ordem explícita e determinística.
- [ ] BackdropLayer é fullscreen e não consulta nem exclui bounds da folha.
- [ ] SheetSurfaceLayer e ContentLayer são unidades lógicas distintas dentro de SheetAssemblyGroup.
- [ ] HeaderLayer, incluindo título e subtítulo do layout ativo, é separado dos renderers Ícones/Cartões/Lista/Configurações.
- [ ] O subtítulo do cabeçalho corresponde ao rótulo do layout de apresentação ativo.
- [ ] Exatamente um renderer de PresentationLayer está ativo por vez.
- [ ] A troca de modo não altera biblioteca, cabeçalho ou organização subjacente.
- [ ] FolderOverlayGroup é composto acima da folha/conteúdo, com propriedades e animações próprias.
- [ ] Hit-testing respeita a ordem visual e impede cliques atravessarem camadas superiores, salvo transparência a eventos declarada.
- [ ] A arquitetura aceita camadas futuras sem reorganização estrutural do compositor.
- [ ] Camadas lógicas não implicam alocação automática de textura GPU.
- [ ] Grupos que exigem opacidade pós-composição são isolados em alvo transparente reutilizável.
- [ ] O alvo da folha não contém o backdrop e inclui a extensão de sombras/efeitos.
- [ ] O blending usa alpha premultiplicado de forma consistente.
- [ ] Não há readback de pixels para CPU nem alocação de textura por frame.

## 15.7 Configuração

- [ ] Primeira execução cria `config.toml` sem sobrescrever arquivo existente.
- [ ] Caminho XDG é respeitado.
- [ ] Defaults são aplicados a chaves ausentes.
- [ ] Valores inválidos geram mensagem clara e não corrompem a configuração.
- [ ] Alterar valores configuráveis não exige recompilar o programa.
- [ ] Nenhum acesso a disco/desserialização TOML ocorre por frame.

## 15.8 Biblioteca real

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
- observar fluidez sem presumir FPS ou consumo não medidos;
- capturar/inspecionar composição em vários tempos da animação, incluindo o instante em que o backdrop termina e a folha ainda está transparente;
- confirmar que o backdrop continua cobrindo pixels dentro dos bounds da folha;
- validar opacidade de grupo com elementos sobrepostos e semitransparentes;
- validar inclusão de sombras e efeitos nos bounds do alvo intermediário;
- validar ordem de composição e hit-testing entre backdrop, folha, pasta e overlays;
- validar que animar uma camada não modifica o progresso de outra sem dependência explícita.

## 16.5 Verificação visual por screenshot (obrigatória para toda mudança)

A partir da SPEC 3.35, **toda mudança solicitada pelo usuário** (correção, ajuste visual, novo comportamento ou funcionalidade) **deve ser validada por um screenshot do estado que foi alterado**, e esse screenshot **deve ser analisado e conferido contra o resultado esperado** antes de a mudança ser declarada concluída.

Regras:

1. **Captura:** o screenshot do estado exatamente como alterado, com o binário release. A captura é feita por `scripts/capture_states.py` (estados padrão, sandbox `XDG_*` em `/tmp`, aviso `notify-send` + espera antes de cada tomada, `timeout` curto por ação, app fechado ao final de cada estado) ou por captura manual do usuário. A IA **não toma controle da interface** (ydotool proibido desde 2027-01-01); quando não puder capturar, solicitar o screenshot ao usuário antes de declarar a mudança concluída.
2. **Avaliação:** o screenshot deve ser avaliado contra o requisito alterado nesta SPEC e, quando o item for visual, contra as referências visuais aplicáveis (`docs/LAUNCHOS_UI_REFERENCE.md` / `docs/LAUNCHOS_UI_REFERENCE_4K.md`). A mudança só está **atingida** quando o screenshot mostra o resultado esperado.
3. **Iteração:** se o screenshot não mostrar o resultado esperado, a mudança não está concluída — corrigir, recompilar e recapturar até confirmar.
4. **Evidência:** o snapshot `NN_PROJECT_STATUS.md` registra quais screenshots foram avaliados e o veredito de cada um (atingido / não atingido / pendente).
5. **Exceção honesta:** quando a verificação por screenshot for impossível (sem display/compositor acessível), a mudança deve ser reportada explicitamente como **não verificada visualmente** — nunca como verificada.
6. **Compilar e testes não substituem:** `cargo check` e `cargo test` verdes são necessários, mas não substituem a validação visual desta seção.

---

# 17. Escopo e decisões pendentes

A arquitetura geral de composição por camadas está **APROVADA** nesta versão 3.0. Não são mais decisões pendentes: backdrop fullscreen independente; separação lógica entre superfície e conteúdo; cabeçalho/título separado dos renderers; apresentações como modos alternativos de uma mesma camada de conteúdo; pasta aberta como overlay acima da folha; suporte a animações locais e de grupo; ponto de extensão para overlays futuros; e isolamento GPU somente quando exigido por efeitos de grupo.

Os seguintes temas ainda precisam de decisões específicas antes de serem tratados como requisitos rígidos:

1. **Pastas aninhadas:** permitir ou não uma pasta dentro de outra.
2. **Duplicação de aplicativos:** permitir o mesmo app na raiz e em múltiplas pastas.
3. **Prévia de pasta:** quantidade e disposição dos ícones na miniatura.
4. **Abertura de pasta:** tamanho, posição exata, animação, comportamento de retorno e fechamento.
5. **Múltiplas pastas abertas:** permitir apenas uma pasta aberta por vez ou várias.
6. **Tags:** se serão adicionadas além das pastas.
7. **Categorias automáticas:** filtros baseados nas categorias Freedesktop e seu lugar na UI.
8. **Ordenação:** manual, alfabética, por categoria, frequência/recência ou combinação.
9. **Favoritos e recentes:** necessidade e posição na interface.
10. **Persistência do modo de visualização:** **APROVADO** — a última escolha do usuário (layout de apresentação e tema) substitui o default do TOML por meio do estado de sessão em `XDG_STATE_HOME` (seção 11.7); o item permanece listado como registro da decisão.
11. **Animações de conteúdo:** timings e curvas de título, pesquisa, seletor e troca entre Ícones/Cartões/Lista/Configurações.
12. **Fechamento animado da folha:** curva, duração, reversão e possibilidade de desativar.
13. **Parâmetros TOML por camada:** formato exato da futura estrutura de configuração para trilhas de animação e propriedades locais.
14. **Efeitos adicionais:** blur próprio de cada camada/grupo, máscaras e filtros além da integração existente com Hyprland.
15. **Prioridade entre overlays globais:** ordem exata entre menus, drag previews, tooltips, diálogos e notificações quando coexistirem.
16. **Transformações durante transições:** regras detalhadas para coordenadas/âncoras de pastas e overlays se a folha ainda estiver animando ou for redimensionada.
17. **Localização:** idioma padrão e estratégia de tradução.
18. **Blur do wallpaper:** integração futura opcional com Hyprland.
19. **Atalho global:** mecanismo de ativação do lançador; provavelmente será configurado pelo Hyprland, mas ainda não há integração própria aprovada.
20. **Política de atualização da biblioteca:** atualização ao abrir, monitoramento de diretórios ou comando manual.
21. **Critério de remoção de entradas obsoletas:** comportamento quando um aplicativo é desinstalado.

A IA pode propor alternativas e recomendações, mas não deve inventar respostas definitivas para esses pontos. Decisões devem ser registradas quando aprovadas.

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
14. Não trocar a pilha de UI/renderização (atualmente **Rune**) sem apresentar uma justificativa técnica e discutir a mudança com o usuário. A migração Iced + wgpu + `iced_layershell` → Rune foi solicitada e aprovada pelo usuário (SPEC 3.1, ver seção 3.2).
15. Preservar a distinção entre camada lógica, grupo de composição, widget/primitiva e alvo GPU.
16. Nunca excluir a região da folha do backdrop para contornar efeitos de opacidade; a solução deve respeitar a composição isolada prevista na seção 4.10.
17. Não aplicar opacidade pós-composição de grupo multiplicando o framebuffer de destino que já contém o backdrop.
18. Não criar uma textura GPU por camada lógica automaticamente; justificar cada isolamento por efeito ou necessidade medida.
19. Manter z-order e hit-testing explícitos e coerentes.
20. Manter o título/cabeçalho separado dos renderers de apresentação e a pasta aberta em overlay acima do conteúdo principal.
21. Novas camadas devem declarar herança de transformações/opacidade, coordenadas, z-order, clipping e política de eventos.
22. Validar toda mudança solicitada por screenshot do estado que foi alterado (seção 16.5): capturar (ou solicitar ao usuário), analisar e conferir se o resultado esperado foi alcançado antes de declarar a mudança concluída; quando a verificação for impossível, reportar explicitamente como não verificada visualmente.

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
| 3.0 | 19/12/2026 | Substitui a composição 2.1 por uma arquitetura hierárquica e extensível de camadas: backdrop fullscreen independente; SheetSurfaceLayer e ContentLayer dentro de SheetAssemblyGroup; HeaderLayer separado dos renderers Ícones/Cartões/Lista; FolderOverlayGroup sobre a folha; e raiz para overlays futuros. Separa camada lógica de grupo e alvo GPU, define animações locais e de grupo, estabelece opacidade pós-composição com isolamento offscreen reutilizável quando necessário e proíbe excluir os bounds da folha do backdrop ou multiplicar o framebuffer de destino que contém o fundo. Atualiza critérios de aceitação, testes e arquitetura de software de referência. |
| 3.1 | 28/12/2026 | Converte a pilha de UI de Iced 0.14 + wgpu + `iced_layershell` 0.19 para a biblioteca **Rune** (interface, renderer GPU e layer-shell Wayland `wlr-layer-shell` em um único framework), a pedido do usuário. Atualiza a seção 3.2, a restrição 14 e o resumo normativo; remove a dependência de um patch vendor em `iced_wgpu` para opacidade de grupo. A arquitetura de camadas da seção 4 é preservada e passa a ser expressa com `El`. |
| 3.2 | 29/12/2026 | Adiciona o modo Configurações (`settings`) como quarto renderer de `PresentationLayer` (`SettingsPanel`), com painel próprio não acoplado à pesquisa; o subtítulo do `HeaderLayer` passa a corresponder ao rótulo do layout ativo (lido dos rótulos do seletor); o `ViewModeSwitch` exibe ícones por layout em vez de rótulos textuais. Atualiza as seções 4.5, 6.6, 7.1, 7.2, 11.5, os critérios de aceitação e o resumo normativo. |
| 3.3 | 29/12/2026 | O `ViewModeSwitch` destaca o modo ativo pela inversão do ícone (glifo na cor da folha sobre pílula na cor primária do texto), sem cor de destaque azul; `active_background_color` passa a ser legada e ignorada. O tamanho dos glifos do seletor (`icon_font_size`) é dobrado de `18` para `36`. Atualiza as seções 7.2, 7.8 e 11.5 e o resumo normativo. |
| 3.4 | 29/12/2026 | Correção a pedido do usuário: a pílula de seleção do `ViewModeSwitch` volta a usar o azul `active_background_color`; o que muda no modo ativo é a cor do ícone, que é invertido (glifo na cor da folha em vez da cor primária do texto). `active_background_color` deixa de ser legada. Atualiza o cabeçalho, as seções 7.2, 7.8 e 11.5 e o resumo normativo. |
| 3.5 | 29/12/2026 | Correção a pedido do usuário: o backdrop deve cobrir toda a saída, inclusive a barra do Noctalia. `exclusive_zone` negativo passa a mapear para "ignorar zonas exclusivas de outras superfícies" (antes colapsava para "nenhuma zona", e a superfície parava antes da barra). Atualiza o cabeçalho, a seção 11.3 e o resumo normativo. |
| 3.6 | 29/12/2026 | A pedido do usuário: o ícone do modo Cartões no `ViewModeSwitch` passa a ser desenhado como uma pilha de retângulos arredondados (um cartão sobre o outro) em vez de um glifo único, para comunicar "cartões"; a pilha é composta por primitivas, monocromática e independente de fonte, e herda a cor/inversão do seletor ativo. Atualiza a seção 7.2 e o cabeçalho. |
| 3.7 | 29/12/2026 | Refinamento a pedido do usuário: a pilha de três cartões foi avaliada como ruim e o ícone do modo Cartões passa a usar exatamente dois cartões empilhados verticalmente, com proporções ajustadas (cartões mais altos, vão menor). Atualiza a seção 7.2 e o cabeçalho. |
| 3.8 | 29/12/2026 | Correção a pedido do usuário: a pilha de dois cartões do modo Cartões estava ancorada no topo da caixa do ícone; passa a ser centralizada no eixo vertical (mantendo a centralização horizontal). Atualiza a seção 7.2 e o cabeçalho. |
| 3.9 | 30/12/2026 | Separa a aparência em temas intercambiáveis: as cores e opacidades (`[background]`, `[sheet]`, `[colors]` e cores/opacidades de `[ui.*]`) saem do `config.toml` e passam para `theme_day.toml` / `theme_night.toml`, selecionados pela chave `theme`. O `config.toml` fica enxuto (seletor + preferências não-tema). O programa embute e copia os temas na primeira execução e os mescla em memória na carga, com precedência para chaves explícitas do usuário. Adiciona a seção 11.6 e atualiza 7.8, 11.2 e o resumo normativo. |
| 3.10 | 30/12/2026 | O modo Configurações ganha um botão interativo de tema que alterna entre "day" e "night" em tempo de execução, recarregando a configuração com a sobreposição do tema oposto. A escolha por este botão não é persistida em disco. Atualiza a seção 11.6 e o resumo normativo. |
| 3.11 | 30/12/2026 | No `ViewModeSwitch`, cada ícone de layout passa a ser desenhado em um quadrado fixo idêntico (botões de lado fixo; a pilha de dois cartões do modo Cartões é escalada para preencher a caixa do ícone), de modo que os quatro botões são sempre do mesmo tamanho; ao passar o cursor sobre o ícone de um layout, um tooltip (balão) exibe o nome desse layout, lido dos rótulos configuráveis de `[ui.mode_switch]`. Atualiza a seção 7.2 e o cabeçalho. |
| 3.12 | 31/12/2026 | Correção a pedido do usuário: os quatro ícones do `ViewModeSwitch` passam a ter **borda/padding idêntica** e **centralização perfeita**. Todos os ícones (Ícones, Cartões, Lista, Configurações) são desenhados por primitivas, cada um preenchendo exatamente a caixa de conteúdo `icon_box × icon_box` nos dois eixos; glifos textuais (métricas de fonte variáveis) são abandonados no seletor. Atualiza a seção 7.2 e o cabeçalho. |
| 3.13 | 31/12/2026 | Reversão parcial a pedido do usuário: o desenho por primitivas do ícone de Configurações (círculo com quatro dentes) foi rejeitado; o ícone volta ao **glifo de engrenagem** ⚙ (`U+2699`) previamente aprovado, renderizado dentro da mesma caixa fixa do botão e **perfeitamente centralizado nos dois eixos** (contêiner `icon_box × icon_box` com `.center()`). Ícones, Cartões e Lista seguem desenhados por primitivas. Atualiza a seção 7.2 e o cabeçalho. |
| 3.14 | 31/12/2026 | Ajuste a pedido do usuário: o glifo de engrenagem do modo Configurações estava pequeno; passa a ser ampliado em **1,3× (≈30%)** dentro da caixa do botão, com o contêiner de centralização crescendo junto com o glifo — o glifo permanece perfeitamente centralizado nos dois eixos. Atualiza a seção 7.2 e o cabeçalho. |
| 3.15 | 30/12/2026 | Ajuste a pedido do usuário: a ampliação de 1,3× foi considerada "quase" correta; o glifo de engrenagem passa a ser ampliado em **1,4× (≈40%)** em relação ao tamanho original (pré-ampliação), com o contêiner de centralização crescendo junto com o glifo — o glifo permanece perfeitamente centralizado nos dois eixos dentro do cartão fixo. Atualiza a seção 7.2 e o cabeçalho. |
| 3.16 | 31/12/2026 | Ajuste a pedido do usuário: a ampliação de 1,4× (≈40%) ainda não ficou boa; o glifo de engrenagem passa a ser ampliado em **1,45× (≈45%)** em relação ao tamanho original, com o contêiner de centralização crescendo junto com o glifo — o glifo permanece perfeitamente centralizado nos dois eixos dentro do cartão fixo. Atualiza a seção 7.2 e o cabeçalho. |
| 3.17 | 31/12/2026 | O layout Configurações, antes formatado como linhas de largura total ao estilo Lista, passa a ser apresentado como **grade de cartões de largura fixa com duas colunas**, espelhando a estrutura do layout Cartões; novas chaves `[ui.settings].columns`, `column_spacing` e `card_width`. Atualiza as seções 7.2, 11.5 (`[ui.settings]`) e o cabeçalho. |
| 3.18 | 01/01/2027 | Correção a pedido do usuário: a largura do cartão do layout Configurações deixa de ser fixa/independente e passa a ser **derivada em runtime como metade do conteúdo disponível**; se esse cartão ficasse abaixo de um mínimo físico de `min_card_width_inches` polegadas (lido do **EDID do kernel** via `/sys/class/drm`, independente do compositor), a grade **colapsa para uma coluna única** em largura total. A chave `[ui.settings].card_width` fica DEPRECATED/ignored; nova chave `min_card_width_inches` (default `3.0`). Novo módulo `src/screen.rs` lê o tamanho físico do painel do EDID (bytes 0x15/0x16) e converte o mínimo para pixels lógicos da saída. Atualiza as seções 7.2, 11.5 (`[ui.settings]`), o resumo normativo e o cabeçalho. |
| 3.19 | 01/01/2027 | A pedido do usuário: quando **não há dados do monitor** (o kernel não reporta tamanho físico — sem EDID válido ou sysfs ilegível), o limite de colapso da grade do layout Configurações passa a ser **`min_card_width_fallback_fraction` da largura lógica da tela** (padrão `0.10` = 10% da tela), em vez de manter a grade multicoluna sem verificação; `0` desativa o limite. `src/screen.rs` ganha `fallback_min_width_px` e `effective_min_width_px`; `settings_min_width_px` passa a retornar `f32` (físico ou contingência) em vez de `Option<f32>`. Nova chave `[ui.settings].min_card_width_fallback_fraction` (default `0.10`, validada em 0.0–1.0). Atualiza as seções 7.2, 11.5 (`[ui.settings]`), o resumo normativo e o cabeçalho. |
| 3.20 | 01/01/2027 | A pedido do usuário: nos cartões do layout Configurações, o rótulo que contém o valor do parâmetro (fundo azul, texto branco — incluindo o botão dia/noite no cartão do tema) passa a ser **ancorado à direita do cartão**, respeitando todos os valores de padding/borda do cartão. Implementação: a linha interna de cada cartão (`setting_card` e `theme_toggle_card` em `src/ui.rs`) passa a ocupar a caixa de conteúdo do cartão (`.w_full()` = 100% da largura após padding/borda), de modo que o espaçador `grow(1.0)` absorve o espaço livre e empurra o rótulo para a borda direita da caixa de conteúdo. Atualiza a seção 7.2, o resumo normativo e o cabeçalho (a linha de versão do cabeçalho, antes desatualizada em 3.18, é realinhada à baseline 3.20). |
| 3.21 | 01/01/2027 | A pedido do usuário (com pesquisa XDG): o estado da interface da sessão anterior — **último layout de apresentação aberto** e **tema ativo** — passa a ser persistido em `$XDG_STATE_HOME/ali-glass/state.toml` (fallback `~/.local/state/ali-glass/state.toml`, XDG Base Directory Specification) e sobrescreve o `config.toml` na inicialização, com precedência defaults < tema < `config.toml` < `state.toml`. Novo módulo `src/state.rs`: carga tolerante (arquivo ausente/inválido/schema estrangeiro ignorado), gravação atômica (temp + rename) com diretório `0700`/arquivo `0600`, gravação apenas em eventos do usuário. O botão de tema do modo Configurações passa a persistir a escolha (a 3.10 registrava o contrário). Resolve o item 10 dos temas pendentes da seção 17. Adiciona a seção 11.7 e atualiza 11.5, 11.6, 12, 17 e o resumo normativo. |
| 3.22 | 01/01/2027 | A pedido do usuário: o layout **Configurações (`settings`) não vale como último layout usado** — somente os layouts que apresentam programas (`icons`, `cards`, `list`) atualizam `last_view_mode` em `state.toml`. `src/state.rs`: `valid_view_mode` passa a rejeitar `settings` (estado legado gravado por build anterior é ignorado na carga) e `UiState::new` passa a receber `Option<&str>` (sem layout de apresentação, a chave `last_view_mode` é omitida e o `default_view` do `config.toml` permanece). `src/main.rs`: `State` ganha `last_presentation_layout: Option<&'static str>` — `set_view_mode` só o atualiza para layouts de apresentação (`ViewMode::is_presentation_layout`, novo método em `src/ui.rs`) e `persist_session` grava esse valor; abrir Configurações preserva o último layout de apresentação gravado. Teste novo `settings_never_counts_as_last_layout`. Atualiza a seção 11.7, o resumo normativo e o estado da seção 0. |
| 3.23 | 01/01/2027 | A pedido do usuário (após engenharia reversa do app de referência **LaunchOS**, em `assets/`): o acabamento visual das superfícies de apresentação passa a seguir o estilo LaunchOS, mantendo Rust + Rune + Wayland + XDG. `src/ui.rs`: novos helpers `tile_gradient` (gradiente vertical derivado da cor do aplicativo — topo mais claro, base na cor do aplicativo), `tile_shadow` (sombra suave escalada com o fade da folha) e `tile_hover` (realce de hover sutil). O tile de ícone de **Ícones** (`icon_tile`) ganha gradiente + sombra + hover (tratamento completo LaunchOS); os ícones de **Cartões** (`app_card`), **Lista** (`app_list_row`) e **Configurações** (`setting_card`/`theme_toggle_card`) ganham gradiente + sombra; as superfícies de cartões, linhas de lista e cartões de configurações ganham sombra correspondente que as eleva da folha. O gradiente é derivado da cor do aplicativo, portanto **não há novas chaves de configuração**. O fundo/backdrop e a folha/foreground permanecem inalterados. Atualiza a seção 7.2, o resumo normativo e o cabeçalho. |
| 3.24 | 01/01/2027 | A pedido do usuário: o layout **Ícones** passa a distribuir os aplicativos numa **grade fixa de colunas × linhas ao estilo do LaunchOS** (após engenharia reversa do app de referência em `assets/`). `src/config.rs` + `config/default.toml`: novas chaves `[ui.icons] rows` (linhas por página), `grid_mode` (`scroll`/`pages`) e `max_grid_width` (largura máxima da grade), com validação. `src/ui.rs`: `icons_view` reescrita — grade fixa de `columns × rows`, tamanho do ícone derivado da largura da célula (limitado por `icon_size`), grade centralizada e limitada por `max_grid_width`; `grid_mode = "scroll"` mantém a grade rolável única e `"pages"` divide em páginas fixas com indicador de páginas; cartão no modo Configurações alterna o estilo (`toggle_grid_mode`). `src/main.rs`: `State.icons_page` e `toggle_grid_mode` (a escolha é persistida no estado da sessão). Teste novo `icon_grid_distribution_defaults_and_validation`. O `config.toml` do usuário é migrado para valores ao estilo LaunchOS (backup `config.toml.bak.20261231-232159`). Atualiza a seção 7.2, 7.3, o resumo normativo e o cabeçalho. |
| 3.25 | 01/01/2027 | Correção a pedido do usuário: o modo **`pages`** da grade de Ícones estava quebrado — renderizava **todos** os aplicativos de uma vez (sem recorte por página), extrapolando a folha e o monitor e empurrando o indicador de páginas para fora da tela. `src/ui.rs`: novo helper puro `paginate` (recorta a lista filtrada na página atual `columns × rows`, conta as páginas e limita o índice atual) e `fit_paged_icon_size` (reduz o ícone — até um piso mínimo — para que todas as linhas da página mais o indicador caibam na altura de apresentação disponível); `icons_view` passa a renderizar **apenas a página atual** e a ajustar a altura da página. `src/main.rs`: `State.header_height` mede em runtime a altura do cabeçalho (independente do conteúdo; semeia uma estimativa por fontes até a primeira medição) e `sheet()` calcula a altura de apresentação disponível repassada a `app_presentation`/`icons_view`. Testes novos `paginate_*` e `fit_paged_icon_size_*`. Atualiza a seção 7.2 e o resumo normativo. |
| 3.26 | 01/01/2027 | A pedido do usuário: (1) o **estilo de grade de ícones (`scroll`/`pages`) passa a ser lembrado após reexecução** — `toggle_grid_mode` persiste a escolha no estado da sessão e a chave `[interface] grid_mode` entra no schema de `state.toml` (`src/state.rs`: novo campo em `InterfaceState`, `UiState::new` recebe o estilo, `valid_grid_mode` e aplicação em `apply_session` sobrescrevendo `ui.icons.grid_mode`; estado legado sem a chave continua válido); (2) em modo `pages`, a **roda do mouse muda de página** — um entalhe para baixo avança uma página, para cima retorna, com limites nas extremidades e zona morta contra jitter (`src/ui.rs`: `on_wheel` na grade paginada + helpers puros `wheel_page`, `page_count` e `filtered_apps`; a contagem acompanha a lista filtrada). Testes novos `grid_mode_roundtrips_and_invalid_values_are_ignored`, `legacy_state_without_grid_mode_loads`, `page_count_matches_the_paginate_page_math`, `wheel_page_advances_retreats_and_clamps` e `wheel_page_navigation_follows_the_filtered_list`. Atualiza as seções 7.2, 11.7, o resumo normativo e o cabeçalho. |
| 3.27 | 01/01/2027 | A pedido do usuário (implementação das referências `docs/LAUNCHOS_UI_REFERENCE.md` e `docs/LAUNCHOS_UI_REFERENCE_4K.md`), o estilo visual **LaunchOS** é aplicado ao layout **Ícones** dentro da folha, com inspiração nos demais layouts, mantendo Rust + Rune + Wayland + XDG, **sem** dock e **sem** elementos exclusivos do macOS (Finder/Lixeira/indicadores de execução/menu bar/janela de configurações separada). `src/ui.rs`: (1) a **barra de pesquisa** torna-se uma pílula de vidro LaunchOS (`search_field`) — lupa (`loupe`) à esquerda, campo de uma linha no meio e botão circular «…» (`search_more_button`) à direita que abre Configurações; o raio da pílula é metade da altura. (2) Os **rótulos da grade** passam a **semibold** (`label_font`, peso 600) e **uma linha com reticências** (`ellipsize` + `label_char_budget`, puros e testados). (3) Os **pontos de paginação** (`page_indicator`) ficam no estilo LaunchOS — página ativa em cor sólida, demais esvaecidas — e passam a usar a cor de texto do tema (visível em day/night) em vez do accent fixo; o parâmetro `switch_settings` é removido de `page_indicator`/`icons_view`. Cartões/Lista/Configurações já traziam o acabamento LaunchOS (gradiente/sombra/hover) e herdam a nova barra de pesquisa; o layout Configurações permanece a grade de cartões de duas colunas (sem janela separada). Testes novos `ellipsize_keeps_short_names_and_truncates_long_ones` e `label_char_budget_shrinks_with_narrower_tiles` (70/70). Atualiza as seções 7.2 e 7.6, o resumo normativo e o cabeçalho. |
| 3.28 | 01/01/2027 | A pedido do usuário (avaliação visual por screenshots contra as referências LaunchOS): (1) o **hover do tile de ícone** passa a ser transformação apenas de pintura (`El::hover_scale`, ~5% com sombra mais profunda) — o reflow de vizinhos ao passar o cursor (bug observado) desaparece; (2) os **pontos de paginação** revelam uma cápsula de vidro LaunchOS ao receberem o cursor (UI-04), tintada dos materiais da barra de pesquisa; (3) a **grade de Ícones deriva o tamanho da área disponível** seguindo as proporções da referência: `fit_icon_size` (pura, testada) preenche a largura utilizável (`columns × PITCH_H_FACTOR`) e, em `pages`, ajusta à altura; `icon_size` vira teto quando positivo e **`0` = automático**; `max_grid_width` limita a largura utilizável e **`0` = automático**; (4) o layout **Configurações** ganha um cartão de **tamanho de ícone por layout** (ciclo de presets com `Auto`) além do cartão de estilo de grade; (5) `config/default.toml` e o `config.toml` do usuário migram para `icon_size = 0` / `max_grid_width = 0` (automático; backup `config.toml.bak.20270101-014709`). Atualiza as seções 7.2 e o resumo normativo. |
| 3.31 | 01/01/2027 | A pedido do usuário: o tamanho do ícone definido no cartão de Configurações deixa de ser teto e passa a ser **autoritativo** no layout Ícones. Antes, `fit_icon_size` derivava o tamanho automático e usava o valor configurado apenas como teto — quando o tamanho automático já era menor que todos os presets, ciclar o tamanho em Configurações mudava o rótulo do cartão mas nunca os ícones renderizados (bug relatado pelo usuário com preset de 256px sem efeito visual). Agora `icon_size` positivo é o tamanho renderizado e a contagem de colunas se reduz (`fit_icon_size` retorna `(ícone, colunas)`) para que a grade caiba na largura utilizável sem extrapolar a folha; `0` mantém o tamanho automático (proporções da referência) com todas as colunas; o modo `pages` continua limitando o tamanho pela altura da página. Nenhuma chave de configuração nova; a seção 7.2 e o resumo normativo são atualizados. |
| 3.32 | 02/01/2027 | Correção a pedido do usuário: a **última linha de todas as grades** (Ícones, Cartões e Configurações) não deve mais ser centralizada — seu primeiro elemento deve alinhar-se verticalmente ao primeiro elemento das demais linhas. Causa: cada linha era uma linha de largura variável (conteúdo) dentro de uma coluna `items_center`, então a linha final incompleta era centralizada e seu primeiro item saía da coluna. Agora cada linha — inclusive a última — ocupa a **largura total da grade** (`grid_row_width`, pura e testada: `colunas × item + intervalos`), os itens se alinham a partir do início da linha (alinhamento principal padrão do flexbox) e o bloco da grade permanece centralizado na folha. Nenhuma chave de configuração nova; as seções 7.1/7.2 e o resumo normativo são atualizados. |
| 3.34 | 01/01/2027 | Correção de implementação pedida pelo usuário: a **rolagem da roda no modo `pages` estava invertida** — o mapeamento de `src/ui.rs` (`wheel_page`) assumia delta positivo para "para baixo", mas o Rune segue a convenção `wl_pointer` (rolar para baixo chega como delta **negativo**). O sinal foi corrigido (delta negativo avança, positivo retorna), a zona morta e os limites nas extremidades permanecem, e o comentário do código normatiza a convenção. Testes `wheel_page_advances_retreats_and_clamps` e `wheel_page_navigation_follows_the_filtered_list` atualizados para a convenção correta; verificação ao vivo com mouse físico do usuário confirmou a direção em ambos os sentidos. A seção 7.2 registra a convenção de sinal. |
| 3.33 | 02/01/2027 | A pedido do usuário: em **todos os layouts** o espaço entre a barra de pesquisa e os objetos da apresentação passa a ser **metade** do espaço entre a barra de pesquisa e o limite superior da folha. `src/main.rs` (`sheet()`): o espaçamento do `ContentLayer` deriva de `altura_da_folha_consolidada · padding_top + sobra_da_linha_acima_da_pílula`, dividido por dois, em vez de usar `layout.section_spacing`; o orçamento vertical da `PresentationLayer` aplica o mesmo valor, de modo que a grade absorve o espaço restante sem extrapolar a folha. `src/config.rs` + `config/default.toml`: `layout.section_spacing` marcado como descontinuado/ignorado (mantido no schema para arquivos existentes). Seções 7.6 e o resumo normativo atualizados. |
| 3.30 | 02/01/2027 | A pedido do usuário, **qualquer clique do mouse devolve o foco ao campo de pesquisa**: `src/ui.rs` ganha a chave estável do campo (`SEARCH_KEY = "ali-glass-search"`, aplicada por `El::key` no `text_input`) e `src/main.rs` passa a observar toda pressão de ponteiro (`El::on_any_press` na raiz, observador de janela que roda antes dos tratadores do próprio clique) e a pedir o foco no `poll` (`Tx::focus(SEARCH_KEY, false)`), suprimindo o pedido quando o foco já está dentro do campo (`needs_search_focus`/`Tx::focus_within`). O pedido é adiado de propósito: feito dentro do tratador do clique, um controle focável clicado (botão de modo, botão de tema, lista rolada) recuperaria o foco em seguida. Teste novo `search_field_focus_key_is_stable_and_unique`. Nenhuma chave de configuração nova; a seção 7.6 normatiza a política. |
| 3.29 | 02/01/2027 | A pedido do usuário: (1) a **barra de pesquisa passa à primeira linha do `HeaderLayer`**, ao meio — entre o título (esquerda) e o `ViewModeSwitch` (direita), nas extremidades da linha; as duas zonas laterais com `grow(1.0)` dividem o espaço restante e a pílula fica centrada na linha — a árvore de referência da seção 4 e a seção 7.6 são atualizadas; (2) o **texto interno do campo de pesquisa é centralizado** (`El::align(Align::Center)` sobre o `text_input`, afetando conteúdo digitado e placeholder); (3) a **lupa vira desenho vetorial** (anel da lente + cabo diagonal, `Shape::stroke_svg` em view box 24×24 com terminais arredondados) substituindo o círculo simples com borda que o usuário rejeitou por não comunicar "lupa". Nenhuma chave de configuração nova. |
| 3.35 | 01/01/2027 | A pedido do usuário, nova diretriz normativa de verificação: **toda mudança solicitada deve ser validada por um screenshot do estado que foi alterado**, e o screenshot deve ser **analisado e conferido contra o resultado esperado** antes de a mudança ser declarada concluída; se o screenshot não mostrar o resultado esperado, a mudança não está concluída (iterar até confirmar); quando a verificação for impossível, reportar explicitamente como não verificada visualmente. Capturas via `scripts/capture_states.py` ou pelo usuário — a IA não toma controle da interface (ydotool proibido desde 2027-01-01). `cargo check`/`cargo test` não substituem a validação visual. Adiciona a seção 16.5, o item 22 da seção 18, o Estado do cabeçalho e o resumo normativo. |
| 3.36 | 02/01/2027 | A pedido do usuário, a configuração passa a ser uma **pilha de três camadas**: (1) **default** embutido no executável (`config/default.toml` + temas embutidos), carregado primeiro como baseline; (2) **config do usuário** em `$XDG_CONFIG_HOME/ali-glass/`, criado na primeira execução, editável, com precedência sobre o default; (3) **config da sessão atual (current)** em `$XDG_STATE_HOME/ali-glass/` (XDG Base Directory — estado que sobrevive entre invocações), onde o layout Configurações grava as opções alteradas na sessão, com precedência sobre a do usuário. Cada camada mantém cópias de **todos** os arquivos de configuração (`config.toml`, `theme_day.toml`, `theme_night.toml`) — novo módulo `src/layers.rs` (`LAYER_FILES`, `ensure_layer` semeia sem sobrescrever, `set_key`/`remove_key`/`get_key` atômicos, dir `0700`/arquivo `0600`). `src/config.rs`: `build()` mescla default → tema → config usuário → tema usuário → config atual → tema atual; `user_effective` é a instantânea de comparação; `is_setting_modified` marca opções cuja camada atual difere do usuário; `record_current` grava na camada atual; `save_setting_to_user` (ação do lápis) persiste no config do usuário e remove a sobreposição temporária. `src/main.rs`: `toggle_theme`, `toggle_grid_mode` e `cycle_icon_size` gravam na camada atual via `record_current`; `persist_setting_to_user` recarrega após gravar. `src/ui.rs`: cartão de opção modificada ganha chip âmbar de modificação + botão-lápis ao lado do valor. Testes novos em `src/layers.rs` (`set_and_remove_keys_roundtrip`, `ensure_layer_seeds_missing_files_from_seed_dir_then_embedded`, `read_table_tolerates_missing_file`) e `src/state.rs` (`icon_sizes_roundtrip_and_override_configuration`). Reordena a seção 11.6 (agora "Arquivos de configuração e pilha de três camadas", com 11.6.1 para os temas) e atualiza o Estado e o resumo normativo. |
| 3.37 | 02/01/2027 | A pedido do usuário, a política de conteúdo das camadas de configuração é redefinida: a camada do **usuário** é semeada na primeira execução com **exemplos comentados** do que é possível modificar (nenhuma chave habilitada — o programa já resolve tudo do default embutido) e a camada da **sessão atual** passa a conter **apenas a diferença** em relação à camada do usuário (padrão embutido + modificações do usuário em `.config`), nunca uma cópia exaustiva — stubs vazios na semeadura e poda a cada carga/`record_current` de chaves já coincidentes (migrando arquivos exaustivos gravados por versões anteriores). `src/layers.rs`: `seed_user_layer`/`seed_current_layer` e `commented_example` substituem `ensure_layer`; `write_config_table` preserva o cabeçalho-comentário de cada camada. `src/config.rs`: `build()` poda a camada atual após a carga; `record_current`/`save_setting_to_user` gravam com o cabeçalho da camada (o lápis preserva os exemplos comentados do config do usuário); novos testes `seed_user_layer_writes_commented_examples_only`, `seed_current_layer_writes_empty_stubs_only` e `prune_equal_keeps_only_the_difference_against_the_user_layer`. Seções 11.6/11.6.1, Estado e resumo normativo atualizados; a seção de desempenho (antes duplicada como 11.6) é renumerada 11.8. Verificado: `cargo test --release` 77/77; execução headless do binário release confirmou (a) camada do usuário sem nenhuma chave habilitada e exemplos comentados dos três arquivos, (b) camada atual semeada como stubs e podada — diferença real sobrevive, cópia exaustiva migra para stub. |
| 3.38 | 02/01/2027 | A pedido do usuário, pente-fino nas configurações e no layout Configurações: (1) o layout Configurações passa a expor **apenas as seis opções realmente registráveis** da seção 11.6 — tema, estilo de grade de ícones e tamanho de ícone de cada layout (`icons`/`cards`/`list`/`settings`); as quatro entradas de demonstração que não correspondiam a nenhuma chave de configuração real (cor de destaque, iniciar com o Hyprland, idioma, sobre) foram **removidas** por não existirem como opções de verdade; (2) chaves aposentadas retiradas do `config/default.toml` (`ui.subtitle`, `ui.section_spacing` — já listadas em `RETIRED_KEYS`, removidas também dos configs do usuário e da sessão na carga); (3) corrigida a persistência do lápis: `record_current` mantém o `current_overlay` em memória sincronizado com o arquivo recém-gravado, de modo que uma opção alterada passa a exibir **imediatamente** o chip âmbar de modificação e o lápis (e a mudança vale na sessão sem depender de recarga); (4) configs do usuário e da sessão conferidas e migradas para o formato de três camadas (TOML válido, sem chaves aposentadas, camada da sessão contendo só a diferença). Verificado: `cargo check` 0 avisos; `cargo test --release` 78/78; `cargo build --release` OK; execução headless do binário release com os configs reais carregou sem cair no default embutido. |
| 3.39 | 02/01/2027 | A pedido do usuário («desconsidere o background atual e tente imitar o melhor possível o LaunchOS»), fidelidade visual LaunchOS aplicada a toda a interface: (1) o **raio do tile de ícone é proporcional** ao tamanho (`tile_corner_radius = ícone × TILE_CORNER_FACTOR 0.23`) em vez de raio fixo por layout, e o tile **não tem moldura** (os ícones da referência não têm borda — a profundidade vem do gradiente + sombra); (2) os **rótulos da grade** ganham sombra sutil (`text_shadow`); (3) o **indicador de páginas** segue a geometria da referência (ponto ~9,5px, passo ~25,5px, cápsula ~72×26) escalada pela regra 4K (`page_indicator_geometry`); (4) a **barra de pesquisa** passa a vidro **azul** (`#2C6CA5`) com **conteúdo branco** nos dois temas e **todas as medidas internas escalam pela regra 4K** (`ref_scale = largura/1920`, clamp 0.5–4; `search_pill_width`); o placeholder vira o literal **«Search Applications»**; (5) o **backdrop** passa a um **scrim escuro ~30%** (`opacity 0.30`) ao estilo LaunchOS, no lugar do 0.01 quase transparente. Novos testes `tile_corner_radius_is_proportional_to_the_icon` e `page_indicator_geometry_follows_the_reference_and_scales` (80/80). Atualiza as seções 7.2, 7.6, 7.8 e o cabeçalho. |
| 3.40 | 02/01/2027 | A pedido do usuário («as cores que citei acima, algumas não voltaram ao anterior. refaça.»), as **cores** da interface voltam às anteriores, mantendo a geometria: a barra de pesquisa deixa de ser vidro azul `#2C6CA5` com conteúdo branco e volta aos materiais do tema (`[ui.search].background_color`/`border_color` — vidro claro no dia, vidro escuro à noite — com conteúdo nas cores de texto do tema), e a cápsula dos pontos de paginação volta a seguir o mesmo material; a folha/foreground nunca foi alterada e o scrim escuro ~30% do backdrop é mantido, como pedido. Causa da percepção de que «não voltaram»: os temas são embutidos no executável via `include_str!` e o binário release estava desatualizado (construído antes da reversão) — o binário foi recompilado. Ajusta as seções 7.6, 7.8 (tabela e parágrafos), o Estado, o resumo normativo e este histórico. Geometria (pílula arredondada, lupa vetorial, regra 4K, placeholder «Search Applications»), sombras e raios proporcionais são mantidos. |
| 3.41 | 02/01/2027 | A pedido do usuário («o tamanho padrão do título e do subtítulo estão errados»), o **título** passa a ter, por padrão, o **mesmo tamanho da string da barra de pesquisa** (`[ui].heading_title_size` = `[ui.search].font_size` = `16` logical px) e o **subtítulo** passa a ter **`2/3` do título** (`heading_subtitle_size` = `10.67`). Ambos passam a seguir a **mesma regra de escala 4K** da barra de pesquisa (antes eram px lógicos fixos sem escala), de modo que a igualdade título ↔ texto da pesquisa se mantém em qualquer resolução/escala; a estimativa de altura do cabeçalho (`main.rs`) usa o mesmo fator. Atualiza a seção 7.7 e a tabela de tipografia. |
| 3.42 | 02/01/2027 | A pedido do usuário: (1) o ciclo de tamanho de ícone do layout Configurações passa a usar **Auto + os intervalos padrão 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256** (passo 16) — `ICON_SIZE_PRESETS` passa de 7 para 15 presets e a nova função pura `next_icon_size` (testada) substitui o salto fixo anterior Auto→128: Auto agora salta para o primeiro preset (32) e o ciclo sobe pelos intervalos até 256, voltando para Auto; (2) o símbolo de lápis de uma opção modificada passa a ficar **à esquerda** do rótulo de valor, que permanece o elemento mais à direita do cartão — o argumento não se move quando o marcador aparece ou desaparece. Atualiza as seções 7.2 e 11.6 e o Estado; `docs/67_PROJECT_STATUS.md`. |
| 3.43 | 02/01/2027 | A pedido do usuário, **toda a interface passa a usar a família Inter Variable**: `fc-match "Inter"` caía em Noto Sans (o slot padrão do `AppSpec` é "Inter" e só "Inter Variable" está instalado), então `src/ui.rs` fixa `Family::Named("Inter Variable")` nos dois estilos de texto (`font`/`label_font`, via `UI_FONT`) e `src/main.rs` passa os slots de família do `AppSpec` hospedeiro do overlay e do fallback em janela para `("Inter Variable", "ui-monospace")` — os overlays herdam os slots (`OverlayDefaults::from_spec`), cobrindo também textos desenhados pelo host (tooltips/placeholder). **Política de peso: semibold (600) é usado onde bold seria usado** — auditoria confirmou que nenhum peso ≥ 700 existe na interface; a ênfase das grades continua semibold. Atualiza a seção 7.2 (acabamento visual), o Estado e o resumo normativo; `docs/68_PROJECT_STATUS.md`. |
| 3.44 | 01/01/2027 | A pedido do usuário, o **peso de ênfase passa de semibold (600) para medium (500)**: `label_font` em `src/ui.rs` passa a `TextStyle::new(size, 500.0)` (família Inter Variable inalterada); o corpo continua em 400 e nenhum peso ≥ 700 existe na interface. A política de peso (medium no lugar de bold) permanece; só o valor numérico muda. Atualiza a seção 7.2 (acabamento visual), o Estado e o resumo normativo; `docs/69_PROJECT_STATUS.md`. |
| 3.45 | 01/01/2027 | A pedido do usuário («todas as partes da interface que usam ‘cartões’ têm uma borda em volta, no tema day, muito grossa. diminua pela metade em todos os lugares, não na folha»), a **espessura da borda das superfícies de cartões é reduzida pela metade**: `[ui.cards].border_width`, `[ui.list].border_width` e `[ui.settings].border_width` passam de `1.0` para `0.5` logical px — cobre todos os lugares que usam cartões (layout Cartões, linhas de lista e cartões de configurações). A **borda da folha** (`[sheet].border_width` = `1.2`) e as bordas da barra de pesquisa, do `ViewModeSwitch` e do tile de ícone (`icon_border_width`) permanecem inalteradas. Atualiza o Estado e este histórico; `docs/70_PROJECT_STATUS.md`. |
| 3.46 | 01/01/2027 | A pedido do usuário («torne as configurações do usuário atual, os tamanhos de ícones, o padrão para o aplicativo»), os **tamanhos padrão de ícone do default embutido passam a ser os do config do usuário**: `[ui.icons].icon_size` de `0.0` (automático) para `128.0`, `[ui.cards].icon_size` de `52.0` para `96.0`, `[ui.list].icon_size` de `38.0` para `80.0` e `[ui.settings].icon_size` de `38.0` para `80.0`. A semântica das chaves não muda: valores positivos continuam autoritativos (`fit_icon_size`) e `0` continua sendo o modo automático nas proporções da referência; o ciclo do cartão de Configurações (Auto + 32–256, passo 16) continua disponível. Atualiza o Estado e este histórico; `docs/71_PROJECT_STATUS.md`. |
| 3.47 | 02/01/2027 | A pedido do usuário: (1) a **proporção do rótulo do ícone passa de 0,175 para 3/16 (0,1875)** — como todos os presets são múltiplos de 16, todo rótulo passa a ser **inteiro** (6–48 px; **24 px no ícone padrão 128**). A pesquisa dos valores de fonte mais recomendados (MDN: tamanho base padrão 16px; escalas usuárias 12/14/16/18/20/24px) fundamenta a escolha: 24px é um dos valores padrão mais recomendados e 0,1875 é o candidato mais próximo de 0,175 que preserva a forma/proporção da fonte em todos os presets; o piso de legibilidade (10px) permanece. (2) A **chave morta `[ui.icons].label_font_size` é removida do schema** (`src/config.rs`, `config/default.toml`) e **aposentada** em `RETIRED_KEYS` — configs existentes com a chave continuam a carregar (a chave é descartada na carga). Atualiza a seção 7.2, a lista `[ui.icons]`, o Estado e este histórico; `docs/73_PROJECT_STATUS.md`. |
| 3.48 | 02/01/2027 | A pedido do usuário («aplique o mesmo padrão, a mesma proporção, aos outros layouts, de modo que quando mudarem o tamanho do ícone, o tamanho da fonte mude proporcionalmente»): a proporção 3/16 × ícone da grade de rótulos (3.47) é **generalizada para todos os layouts** — novo helper puro `proportional_font_sizes(icon_size)` em `src/ui.rs`, que devolve `(principal, secundário)` = `(ícone × 0,1875 com piso 10, 2/3 do principal)`; a grade de Ícones usa o principal, os cartões de Cartões/Lista usam principal (título/nome) e 2/3 (descrição/categoria), e os cartões de Configurações usam principal (título e chip de valor) e 2/3 (descrição). **Oito chaves são aposentadas** (`title_font_size`, `description_font_size`, `category_font_size` de `[ui.cards]`; `title_font_size`, `category_font_size` de `[ui.list]`; `title_font_size`, `description_font_size`, `value_font_size` de `[ui.settings]`) — removidas do schema (`src/config.rs`, `config/default.toml`) e listadas em `RETIRED_KEYS` (configs existentes continuam a carregar; as chaves são descartadas na carga). Teste novo `every_layout_scales_its_fonts_with_the_icon_size`; o teste de chaves aposentadas passa a cobrir as novas. Atualiza a seção 7.2, as listas `[ui.cards]`/`[ui.list]`/`[ui.settings]`, o Estado e este histórico; `docs/74_PROJECT_STATUS.md`. |
| 3.57 | 02/01/2027 | A pedido do usuário («o ícone de layout no modo minimalista está deslocado um pouco à direita do que o ícone de pesquisa no modo normal … deve ser centralizado, exatamente ao centro, da posição do ícone de pesquisa, do modo normal»): o **glifo do botão esquerdo do modo Minimalista passa a ser centralizado no centro exato da posição da lupa do modo normal**. Causa: a caixa do botão era um quadrado `SEARCH_SIDE_BUTTON × SEARCH_SIDE_BUTTON` (~28px) com o glifo (~18px) centrado, o que empurrava o desenho `(side − glyph)/2` à direita do ponto da lupa; o modo normal usa um quadrado do tamanho do glifo. Correção: nova função pura `search_side_box(glyph, side)` (`src/ui.rs`) devolve `(largura do glifo, altura da caixa de botão lateral)` — `.center()` do Rune centraliza nos dois eixos (API verificada no checkout vendorizado `rune-el`), então o centro do glifo cai no mesmo ponto do centro da lupa, **e a altura da barra permanece idêntica nos dois modos** (SPEC 3.56 preservada); a proporção do glifo (÷ 1,45) permanece a aprovada. Teste `minimalist_left_button_centres_the_glyph_on_the_loupe` (95 testes no total). Atualiza a seção 7.6, o Estado e este histórico; `docs/83_PROJECT_STATUS.md`. |
| 3.56 | 02/01/2027 | A pedido do usuário, três ajustes nos botões da barra de pesquisa do modo Minimalista: (1) **altura uniforme** — ambos os botões Minimalistas passam a reservar a mesma caixa quadrada de botão lateral (`SEARCH_SIDE_BUTTON`, ~28px na referência) da qual a pílula do modo normal (lupa + «…») também já deriva, de modo que a **altura da barra de pesquisa é idêntica nos dois modos** (antes o modo Minimalista ficava mais baixo porque os botões eram só do tamanho do glifo); o glifo interno continua no tamanho da lupa (`SEARCH_SIDE_ICON`, ~18px). (2) **proporção do ícone de layout** — os ícones primitivos (Ícones/Cartões/Lista) do botão esquerdo passam a ser desenhados a `tamanho ÷ FATOR_OPTICAL` (1,45, `GEAR_OPTICAL_FACTOR`, o mesmo fator pelo qual a engrenagem é ampliada no seletor de layouts), para que tenham a **mesma proporção visual da engrenagem** de Configurações do botão direito; a engrenagem mantém o glifo no tamanho da lupa. (3) **roda do mouse sobre o ícone de layout** — girar a roda sobre o botão esquerdo do modo Minimalista **muda o tamanho do ícone do layout representado como clicar no cartão correspondente em Configurações**: rolar para cima aumenta (`next_icon_size`) e para baixo diminui (`prev_icon_size`, espelho exato do ciclo, nova função pura testada em `src/main.rs`); a ação passa por `State::step_icon_size` (novo), que grava na camada da sessão e persiste como qualquer alteração de Configurações. Convenção de eixo do `wl_pointer` (rolar para cima = `dy` positivo). Atualiza a seção 7.6, o Estado e este histórico; `docs/82_PROJECT_STATUS.md`. |
| 3.55 | 02/01/2027 | A pedido do usuário («vamos fazer um novo modo que pode ser habilitado/desabilitado em 'settings'. chama-se 'Minimalist'»), novo **modo Minimalista** controlado pela chave `[ui].minimalist` (default `false`, `src/config.rs` + `config/default.toml`), apresentável no cartão do layout Configurações como qualquer outra opção da pilha de camadas (seção 11.6). Quando ligado: o título/subtítulo e o `ViewModeSwitch` do `HeaderLayer` somem e a navegação de layout move-se para a barra de pesquisa — **ícone do layout atual à esquerda** (no lugar da lupa; clique cicla `Icons → Cards → List → Icons`, nunca selecionando Configurações; functions puras `next_presentation_layout`, `minimalist_gear_target` e `minimalist_layout_target` em `src/main.rs`, com testes) e **engrenagem à direita** (no lugar dos «…» pontos; abre Configurações e alterna de volta). Ambos os botões herdam o **tamanho da lupa** (`[ui.search].icon_size`) e o mesmo estilo, com **cor neutra que só assume a cor atual de texto sob o cursor — sem azul de seleção** (`State::search_layout_hovered` / `search_gear_hovered`, alimentados por `on_hover_change` — o hover do Rune é verificado no hit-test e exige um alvo de ponteiro próprio, por isso os botões são `button()` com fundo transparente). Com Configurações aberto, **ambos** os botões voltam ao **layout de apresentação anterior** (`State::previous_presentation_layout`, que lê `last_presentation_layout` — o estado de sessão já não registra `settings` como último layout, seção 3.22). O **placeholder da barra passa a nomear o layout ativo** — «Search Applications - Icons» (traço antes do nome; `ui::placeholder_with_layout`) — porque o título é eliminado neste modo. Ações em `src/main.rs`: `State::toggle_settings_layout` e `State::cycle_presentation_layout`, ligados a `Tx::MinimalistLayout` / `Tx::MinimalistSettings`. Atualiza o Estado, as seções 7.6 e 11.5 e este histórico; `docs/81_PROJECT_STATUS.md`. |
| 3.54 | 02/01/2027 | A pedido do usuário («adicione mais uma coluna de ícones no layout 'Icons', por padrão»), a grade de Ícones passa a ter **8 colunas por padrão** (antes 7): `[ui.icons].columns` em `config/default.toml` muda de `7` para `8`. Como 8 colunas de ícone 128 com o passo de referência 2,42× excedem a largura utilizável da folha num monitor 4K (3072 × 0,8 = 2457,6 px; 8 × 128 × 2,42 = 2478 px), o **passo horizontal é ajustado de 2,42× para 2,39×** o tamanho do ícone (`PITCH_H_FACTOR` em `src/ui.rs`), para que a grade de 8 colunas caiba sem que o ajuste de encaixe (`fit_icon_size`) a reduza de volta a 7 colunas (8 × 128 × 2,39 = 2447,4 px ≤ 2457,6 px). A referência LaunchOS medida era 2,42×; 2,39× é uma redução de ~1% imperceptível necessária para a oitava coluna. Teste novo `default_eight_column_grid_fits_at_the_default_icon_size`. Atualiza o Estado, a seção 7.2 e este histórico; `docs/80_PROJECT_STATUS.md`. |
| 3.53 | 02/01/2027 | A pedido do usuário («os subtítulos dos apps ainda estão pequenos» — opção escolhida 3/4 → 18px): a proporção do **texto secundário dos apps** (descrição/categoria) passa de **2/3 para 3/4** do rótulo principal — `subtitle_font_size(main)` em `src/ui.rs` calcula `main × 3/4` e o arredonda à mesma escada par de inteiros recomendados (piso 8). Efeito prático: no estado padrão (principal 24) o secundário passa de 16 para **18 px**, mantendo-se inteiro na escala recomendada, proporcional ao ícone e nitidamente subordinado ao título (18 < 24). Nenhuma chave de configuração é alterada (o tamanho do secundário é derivado). Testes atualizados (`every_layout_shares_one_reference_typography`, `fonts_scale_with_the_icon_size_like_the_icons_grid`, `subtitle_is_always_an_integer_on_the_recommended_ladder`). Atualiza o Estado, a seção 7.2, as tabelas dos layouts e este histórico; `docs/79_PROJECT_STATUS.md`. |
| 3.52 | 02/01/2027 | A pedido do usuário («faça com que os subtítulos dos apps em todos layouts tenham cerca de 2/3 do próprio título do aplicativo. faça com que o valor do subtítulo não seja um número fracionário e sim um inteiro e tente alinhá-lo com um dos valores que são indicados»): o **texto secundário passa a ~2/3 do rótulo principal arredondado ao inteiro recomendado mais próximo** — a função pura `subtitle_font_size(main)` em `src/ui.rs` calcula `main × 2/3` e o arredonda à **escada par de inteiros 8/10/12/14/16/18/20/22/24…** (a escala recomendada MDN/Material 12/14/16/18/20/24 — Material acrescenta 22 — estendida proporcionalmente, como na pesquisa da SPEC 3.47), com piso 8 px; o desvio do encaixe nunca excede 2 px do 2/3 exato. Efeito prático: no estado padrão (principal 24) o secundário segue 16; nos layouts ancorados em 96/80 os valores que antes eram fracionários (10.67, 13.33, 18.67…) passam a inteiros da escala (10, 14, 18…). `proportional_font_sizes` passa a devolver `(principal, subtitle_font_size(principal))`; teste `subtitle_is_always_an_integer_on_the_recommended_ladder` garante a escala par e o desvio ≤ 2 px em todos os presets dos quatro layouts, e o teste de pisos passa a exigir 8 no caso degenerado. Atualiza o Estado, a seção 7.2, as tabelas dos layouts e este histórico; `docs/78_PROJECT_STATUS.md`. |
| 3.51 | 02/01/2027 | A pedido do usuário («faça com que os símbolos no meio dos ícones tenham 50% da altura total dos ícones, e que sejam perfeitamente centralizados. além disso, passe a fonte do layout 'Icones', de semibold(500) para normal(400)»): (1) o **símbolo no centro do tile passa a `tile_glyph_size = ícone / 2`** (50% da altura do ícone; 64 px no ícone padrão 128) e fica **perfeitamente centralizado nos dois eixos** — o glifo sai da caixa dedicada (`Text` sem `align` não ocupa a largura toda, o que deslocava o símbolo) para uma **caixa quadrada que cresce com o glifo e é centrada no tile**, de modo que o centrado vem da geometria da caixa e não da largura do glifo; **quatro chaves são aposentadas** (`placeholder_glyph_size` de `[ui.icons]` e `[ui.list]`, `glyph_scale` de `[ui.cards]` e `glyph_size` de `[ui.settings]`) — removidas do schema (`src/config.rs`, `config/default.toml`) e listadas em `RETIRED_KEYS` (configs existentes continuam a carregar; as chaves são descartadas na carga). (2) **Todos os rótulos passam ao peso normal (400)** — o peso único de texto passa a 400 (`font` em `src/ui.rs`; nenhum estilo usa peso ≥ 500) —, encerrando a política de peso de ênfase medium: a interface passa a usar Inter Variable em peso único 400 e nenhum peso ≥ 500 existe. Atualiza a seção 7.2, a lista `[ui.icons]`, o Estado, o resumo normativo e este histórico; `docs/77_PROJECT_STATUS.md`. |
| 3.50 | 02/01/2027 | A pedido do usuário («faça com que o tamanho de fonte que o layout tem para um ícone de 128 … atribua no layout 'Cards', no 'List' e no 'Settings' em seus tamanhos de ícones padrão (96, 80, 80); quando o ícone aumentar/diminuir, a fonte muda da mesma forma que no layout 'Ícones'»): a tipografia passa a ser **UNA e ancorada na grade de ícones**. `proportional_font_sizes(icon_size, âncora)` em `src/ui.rs` devolve `(principal, secundário) = (24 × ícone / âncora, piso 10; 2/3 do principal)`, onde a âncora é o tamanho de ícone padrão de cada layout (`REFERENCE_ICON_SIZE` 128, `CARDS_DEFAULT_ICON_SIZE` 96, `LIST_DEFAULT_ICON_SIZE` 80 e `SETTINGS_DEFAULT_ICON_SIZE` 80 em `src/config.rs`). **Todos os layouts exibem agora 24 px de rótulo principal no estado padrão** (antes: Cartões 18, Lista 15 e Configurações 15) e a fonte escala linearmente com o ícone, como a grade. As âncoras espelham `config/default.toml` e o teste `typography_anchors_match_the_embedded_defaults` as mantém sincronizadas; testes `every_layout_shares_one_reference_typography` e `fonts_scale_with_the_icon_size_like_the_icons_grid`. Atualiza a seção 7.2, as tabelas/listas dos layouts, o Estado e este histórico; `docs/76_PROJECT_STATUS.md`. |
| 3.49 | 02/01/2027 | A pedido do usuário («a largura do cartão vai ser atrelada a largura do ícone. a partir de agora o cartão terá a largura igual a 3 vezes o ícone atual mais a largura do padding dos dois lados, ou seja padding × 2»): no layout **Cartões** a largura do cartão passa a ser **derivada do tamanho do ícone** — `cards_card_width(icon_size, padding) = 3 × ícone + 2 × padding` (helper puro e testado em `src/ui.rs`) —, de modo que o cartão acompanha o ciclo de tamanho de ícone do layout Configurações (ex.: ícone padrão 96 + padding 15 → cartão 318 logical px). **A chave `[ui.cards].width` é aposentada** — removida do schema (`src/config.rs`, `config/default.toml`) e listada em `RETIRED_KEYS` (configs existentes continuam a carregar; a chave é descartada na carga). As linhas (grade de cartões) continuam na largura total da grade (`grid_row_width`) e o bloco permanece centralizado na folha; padding, colunas, espaçamentos, fontes proporcionais (3.48) e superfícies não mudam. Tabela 7.4 atualizada aos defaults vigentes (ícone 96, borda 0.5, fontes derivadas). Teste novo `cards_card_width_is_three_icons_plus_both_paddings`; o teste de chaves aposentadas passa a cobrir `ui.cards.width`. Atualiza a seção 7.4, a lista `[ui.cards]`, o Estado e este histórico; `docs/75_PROJECT_STATUS.md`. |

---

## Resumo normativo

O Ali Glass deve ser um lançador/biblioteca visual de aplicativos Linux, escrito em Rust, baseado na biblioteca **Rune** (interface + renderer GPU + layer-shell Wayland) e integrado preferencialmente ao Hyprland via layer-shell. Sua cena deve usar uma arquitetura hierárquica, extensível e ordenada de camadas: `BackdropLayer` fullscreen e independente; `SheetSurfaceLayer` e `ContentLayer` como camadas distintas dentro de `SheetAssemblyGroup`; `HeaderLayer` comum e separado dos renderers alternativos de `PresentationLayer` (Ícones, Cartões, Lista e Configurações); `FolderOverlayGroup` composto acima da folha; e uma raiz extensível para menus, previews, tooltips, diálogos, notificações e outros overlays futuros.

Cada camada deve possuir propriedades visuais e trilhas de animação próprias quando aplicáveis. O sistema deve suportar animações locais e de grupo, com herança explícita e determinística. Animação não é uma camada. Camada lógica não implica textura GPU exclusiva: alvos intermediários devem ser usados quando efeitos de grupo, especialmente opacidade pós-composição, exigirem isolamento correto.

O backdrop deve cobrir toda a saída — inclusive painéis/barras que reservam zona exclusiva (a superfície layer-shell ignora essas zonas, `exclusive_zone` negativo) — inclusive a área ocupada futuramente pela folha, e nunca pode ser excluído dos bounds da folha nem ser afetado pela opacidade dela. A folha e seu conteúdo devem ser compostos em alvo transparente isolado quando necessário, receber uma única opacidade de grupo e então ser compostos sobre o backdrop. Pastas e overlays futuros devem respeitar z-order e hit-testing explícitos.

A geometria da folha permanece centralizada, com ocupação padrão de 80% da saída, limite de 3072 × 1728 logical px, padding interno padrão de 10%, cantos superellipse e animação de entrada definida nesta especificação. O backdrop usa preto `#000000` a 1% e fade padrão de 750 ms; a entrada da folha começa após 250 ms e cresce durante 500 ms, começando em 85%, assentando a partir de 95% e usando deslocamento inicial de 25% da altura final. A opacidade padrão do grupo da folha acompanha a mesma curva de `sheet_scale`.

O produto deve oferecer visualizações em ícones, cartões e lista, um modo de configurações, pesquisa e, na versão funcional completa, descoberta de aplicativos `.desktop`, ícones reais, execução segura, pastas/grupos criados e organizados pelo usuário e persistência da biblioteca. O executável deve ter comportamento de instância única toggle: primeira execução abre e a segunda solicita o fechamento da instância ativa por IPC local. Os principais parâmetros devem ser lidos de `~/.config/ali-glass/config.toml` (respeitando XDG), carregados uma vez para estruturas Rust em memória e nunca consultados no ciclo de renderização. A aparência é organizada em temas intercambiáveis (`theme_day.toml` e `theme_night.toml`) selecionados pela chave `theme` no `config.toml` e mesclados em memória na inicialização. A configuração é uma pilha de três camadas — default embutido, config do usuário (`$XDG_CONFIG_HOME/ali-glass`, semeado com **exemplos comentados**, sem chave habilitada) e config da sessão atual (`$XDG_STATE_HOME/ali-glass`, contendo **apenas a diferença** em relação ao config do usuário) —, cada camada com os três arquivos de configuração (`config.toml`, `theme_day.toml`, `theme_night.toml`); opções alteradas na sessão são marcadas no layout Configurações com uma cor de modificação e um símbolo de lápis que as persiste no config do usuário. O modo Configurações oferece um botão que alterna o tema entre "day" e "night" em tempo de execução, recarregando a configuração com a sobreposição do tema oposto; a escolha por este botão é persistida no estado de sessão. No modo Configurações, a largura do cartão é derivada em runtime (metade do conteúdo disponível) e a grade de duas colunas colapsa para uma coluna única em largura total quando esse cartão ficaria abaixo de um mínimo físico de `min_card_width_inches` polegadas, medido contra a largura física real do painel lida do EDID do kernel (independente do compositor); sem dados do monitor, o limite de colapso passa a ser `min_card_width_fallback_fraction` da largura lógica da tela (padrão 10%). No layout **Cartões** a largura do cartão é derivada do tamanho do ícone — exatamente `3 × ícone + 2 × padding` (a chave `[ui.cards].width` foi aposentada; configs existentes continuam a carregar) —, de modo que o cartão acompanha o ciclo de tamanho de ícone do layout Configurações. Em cada cartão de Configurações, o rótulo que contém o valor do parâmetro (fundo azul, texto branco) é ancorado à direita do cartão, respeitando todos os valores de padding/borda do cartão. O estado da interface da sessão anterior — último layout de **apresentação** aberto, tema ativo e estilo de grade de ícones — é persistido em `$XDG_STATE_HOME/ali-glass/state.toml` (o diretório designado pela XDG Base Directory Specification para arquivos de estado que precisam sobreviver entre invocações do aplicativo) e sobrescreve o `config.toml` na inicialização; o layout Configurações não conta como último layout usado (só `icons`, `cards` e `list` atualizam `last_view_mode`; um valor `settings` legado é ignorado na carga); um estado ausente, ilegível, de schema estrangeiro ou com valores inválidos é ignorado e a configuração é usada sem alteração. O acabamento visual das superfícies de apresentação segue o estilo do **LaunchOS**: cada tile de ícone é um squircle com gradiente vertical derivado da cor do aplicativo, sombra suave e realce de hover; as superfícies de cartões, linhas de lista e cartões de configurações recebem sombra correspondente que as eleva da folha; o layout Ícones usa o tratamento completo do LaunchOS e os demais layouts mantêm suas características estruturais; o fundo usa o scrim escuro ~30% do LaunchOS, a barra de pesquisa e a cápsula dos pontos usam os materiais de vidro do tema (o vidro azul com conteúdo branco foi revertido a pedido do usuário) e a folha/foreground permanece inalterada. A família de fontes de toda a interface é a **Inter Variable**, com **peso único normal (400)** em todos os rótulos — o peso de ênfase medium (500) foi aposentado na SPEC 3.51. O layout Ícones distribui os aplicativos numa grade fixa de colunas × linhas ao estilo do LaunchOS, com o tamanho do ícone definido pelo cartão de Configurações (autoritativo; as colunas se ajustam para caber; o padrão embutido é 128) ou automático nas proporções da referência quando `icon_size = 0`, a grade centralizada e limitada por uma largura máxima, e dois estilos de transbordo selecionáveis (`scroll`/`pages`, com indicador de páginas), alternáveis no modo Configurações e persistidos no estado da sessão — em modo `pages` a roda do mouse avança/retorna páginas; cada página em modo `pages` renderiza apenas os itens da própria página e tem a altura ajustada à área de apresentação disponível, de modo que o indicador seja sempre visível e nada ultrapasse a folha ou o monitor. Toda mudança solicitada ao produto deve ser validada por um screenshot do estado que foi alterado, analisado e conferido contra o resultado esperado antes de ser declarada concluída (seção 16.5); capturas são feitas por `scripts/capture_states.py` ou pelo usuário — a IA não toma controle da interface (ydotool proibido desde 2027-01-01) — e, quando a verificação for impossível, a mudança é reportada explicitamente como não verificada visualmente.
