# Status 55 — diretriz normativa: validação de toda mudança por screenshot

**Data:** 2027-01-01
**Baseline normativa:** SPEC 3.34 → **3.35** (desta alteração).
**Status:** diretriz aprovada pelo usuário e incorporada à especificação; nenhuma mudança de código.

## 1. O que este snapshot registra

A pedido do usuário: **a partir de agora toda mudança solicitada deve ser validada por um
screenshot do estado que foi alterado**, e o screenshot deve ser **analisado e conferido
contra o resultado esperado** antes de a mudança ser declarada concluída.

## 2. Alterações na SPEC (3.35)

- **Nova seção 16.5 — "Verificação visual por screenshot (obrigatória para toda mudança)"**:
  captura do estado alterado com o binário release; avaliação contra o requisito da SPEC e,
  quando visual, contra as referências `docs/LAUNCHOS_UI_REFERENCE.md` / `_4K.md`; iteração
  até o screenshot mostrar o resultado esperado; evidência registrada no snapshot de status;
  exceção honesta (reportar explicitamente como "não verificada visualmente" quando a
  verificação for impossível); `cargo check`/`cargo test` não substituem a validação visual.
- **Seção 18, item 22:** diretriz correspondente para a próxima IA.
- **Cabeçalho:** versão 3.34 → 3.35, data 01/01/2027, Estado acrescido da diretriz.
- **Histórico:** linha 3.35 registrada.
- **Resumo normativo:** parágrafo final com a diretriz.

## 3. Restrições existentes respeitadas pela diretriz

- **ydotool proibido desde 2027-01-01** (ordem do usuário): a IA não toma controle da
  interface. Capturas são feitas por `scripts/capture_states.py` (script existe para o
  usuário rodar manualmente; usa sandbox `XDG_*` em `/tmp`, `notify-send` + espera,
  `timeout` curto por ação e fecha o app ao final de cada estado) ou por captura manual do
  usuário. Quando a IA não puder capturar, solicita o screenshot ao usuário antes de
  declarar a mudança concluída.
- Snapshot de status com evidência continua sendo o registro de progresso (SPEC 0.2/0.3).

## 4. Testes executados

- Verificação textual da SPEC 3.35 (seções 16.5, 18 item 22, cabeçalho, histórico e resumo
  normativo presentes) — ver comandos abaixo.
- Nenhuma alteração de código → `cargo check`/`cargo test` não afetados (baseline anterior:
  72/72 verdes, status 54).

## 5. Próximos passos

- Aplicar a diretriz a partir da próxima mudança solicitada: cada entrega inclui screenshot
  do estado alterado, analisado e conferido contra o resultado esperado (ou solicitação ao
  usuário da captura, quando a IA não puder tomá-la).