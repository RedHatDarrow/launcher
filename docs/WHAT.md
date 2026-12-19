Essa é a divisão que devemos manter durante todo o desenvolvimento do Ali Glass.

Os dois documentos têm responsabilidades diferentes e complementares.

## **1.&#x20;**`ALI_GLASS_SPEC.md`**&#x20;— A especificação permanente**

Responde à pergunta: **O que é o Ali Glass e como ele deve funcionar?**

Deve conter tudo que outra IA precisa conhecer para compreender o projeto e continuar seu desenvolvimento:

- Objetivos e visão do projeto.
- Requisitos funcionais e não funcionais.
- Arquitetura e tecnologias escolhidas.
- Comportamento esperado de cada componente.
- Especificações visuais, dimensões e animações.
- Regras de desempenho e segurança.
- Estrutura da configuração TOML.
- Decisões arquiteturais e suas justificativas.
- Critérios de aceitação.
- Restrições que não podem ser violadas.

A SPEC é a referência permanente. Deve ser atualizada quando os requisitos ou decisões do projeto mudarem.

## **2.&#x20;**`NN_PROJECT_STATUS.md`**&#x20;— O estado atual do desenvolvimento**

Responde à pergunta: **Onde estamos e o que falta fazer?**

Deve permitir que outra IA retome o trabalho sem precisar consultar nossas conversas anteriores.

Deve conter:

- Fase atual do projeto.
- Progresso em relação à SPEC.
- Funcionalidades implementadas e efetivamente verificadas.
- Funcionalidades parcialmente implementadas.
- Funcionalidades ainda não iniciadas.
- Estrutura atual dos arquivos e módulos relevantes.
- Bibliotecas e versões efetivamente utilizadas.
- Último resultado de compilação e testes.
- Erros conhecidos e problemas pendentes.
- Decisões tomadas durante a implementação.
- Próximas tarefas, preferencialmente em ordem de prioridade.

O STATUS deve ser atualizado ao final de cada etapa significativa.

## **3. Regra fundamental**

**SPEC**

Define o destino e as regras para chegar lá.

**STATUS**

Define nossa posição atual e o próximo passo.

**Uma regra especialmente importante:** uma funcionalidade só pode ser registrada como implementada e validada no STATUS quando houver evidência disso. Não devemos confundir código escrito com código compilado, nem código compilado com funcionalidade testada.

A numeração será sequencial: `01_PROJECT_STATUS.md`, `02_PROJECT_STATUS.md`, `03_PROJECT_STATUS.md` etc.

** Esta e a metodologia. Vamos adotá-la como regra permanente de documentação do Ali Glass.**
