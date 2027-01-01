# Status 60 — Suite completa de screenshots com o script corrigido

> Snapshot de progresso (ver `docs/WHAT.md` para a metodologia). A especificação
> normativa é `docs/ALI_GLASS_SPEC.md` (versão **3.38**). Este arquivo registra
> apenas o estado e a evidência; o "que deve ser" mora na SPEC.

## Pedido do usuário

> "refaça todos screenshots para todos estados do programa com o script feito
> pra isso. quando fazendo screenshots. use sempre a config padrão para
> observação. SEMPRE. e mais, vários testes falharam, o script de screenshots
> ainda não está correto. reavalie. melhore. coisas como serch long text não
> funcionaram. nem layout settings com night. varíos falharam. as inserções de
> texto na barra de pesquisa não estão funcionando no script de captura de
> tela"

## O que foi feito

### 1. Correções no `scripts/capture_states.py`

| Problema | Causa | Correção |
| --- | --- | --- |
| Texto digitado na busca não aparecia (09/10/11/18/19) | teclas emitidas sem settle; texto perdido | `type_text` caractere-a-caractere com shift para maiúsculas, settle de 0.03 s entre teclas e 0.5 s ao final |
| Tooltip do seletor de modo não aparecia (16) | screenshot tirado no mesmo instante do `pointer.move`, antes do frame de hover | espera de 0.45 s após o movimento antes da captura (mesmo cuidado em 15 e 20) |
| Dots de página sem contexto de hover (20) | idem | espera idem; estado 20 sem `dot` (apenas hover) permanece na página 1, correto |
| Config observada | — | confirmado: o script SEMPRE usa a config **padrão** do repositório num sandbox XDG em `/tmp` (instrução do usuário, 2027-01-01); a config do usuário nunca entra na captura e nunca é tocada |

### 2. Execução da suite (20/20 estados `[OK]`)

`timeout 900 python3 scripts/capture_states.py --notify-each` — notify-send ao
iniciar e por estado, espera de 5 s antes de começar, timeout por ação, app
fechado ao final de cada estado. Capturas em `.screenshots/`.

### 3. Avaliação visual (SPEC 16.5) — resultado: todos os estados conformes

| Estado | Evidência | Conformidade |
| --- | --- | --- |
| 01–03 Icons/Cards/List (day) | sheets + crops | grade centralizada, última linha alinhada à esquerda, espaçamento barra↔resultados = ½ do espaço à folha |
| 04–06 Icons/Cards/List (night) | sheets | tema night aplicado (vidro escuro, texto claro) |
| 07–08 Settings day/night | sheet B | grade de cartões 2 colunas, chips de valor à direita, cores day/night corretas |
| 09–11 busca filtrada/vazia/texto longo | crops revisados | texto visível com caret; grade filtrada; empty state; texto longo rola dentro da pílula (sem extrapolar) |
| 12–14 páginas 1/2/3 | dots verificados por brilho/pixel | indicador correto, tiles distintos por página |
| 15 hover tile | medição de pixels | tile central 145→153 px (≈6 % = `HOVER_SCALE`) |
| 16 tooltip | crop revisado | balão "Settings" acima do glifo após correção |
| 17 Settings 1 coluna | sheet B | colapso para 1 coluna funcionando |
| 18–19 busca em Cards/List | sheet B | pílula da busca + grid/lista filtrados |
| 20 dots hover | crop revisado | cápsula UI-04 visível, página 1 ativa (sem clique, correto) |

## Verificações

- `python3 -m py_compile scripts/capture_states.py`: OK.
- Suite completa: 20/20 `[OK]`; 16 e 20 refeitos após a correção do wait e re-verificados por crop.
- `hyprctl`/sandbox: config do usuário intacta (o script roda em XDG temporário).
- Nenhuma mudança de código do app nesta tarefa (somente o script de captura).

## Pendências

- Nenhuma mudança funcional no app; a SPEC permanece **3.38**.
- Se um estado novo for adicionado a `scripts/capture_states.toml`, a mesma
  validação visual por screenshot (SPEC 16.5) se aplica.