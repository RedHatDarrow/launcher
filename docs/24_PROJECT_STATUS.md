# Ali Glass — PROJECT STATUS 24

> **Tipo de documento:** snapshot de progresso (conforme `docs/WHAT.md`)  
> **Data:** 29/12/2026  
> **Especificação normativa:** `docs/ALI_GLASS_SPEC.md` versão 3.8

## 1. Escopo desta etapa

Correção a pedido do usuário: no `ViewModeSwitch`, os dois cartões do ícone do modo **Cartões** estavam ancorados no topo da caixa do ícone em vez de centralizados no eixo vertical.

## 2. Alterações implementadas

- **`src/ui.rs`** — `cards_stack()`: a coluna dos dois cartões passou de `col().gap(gap).items_center()` para `col().gap(gap).center()`. `items_center()` centraliza apenas o eixo transversal (horizontal) numa coluna vertical; `center()` centraliza também o eixo principal (vertical), posicionando a pilha no meio da caixa do ícone em vez de no topo.

## 3. Evidência

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 35/35 testes passaram.
- `cargo build --release`: binário `target/release/ali-glass` recompilado.
- Verificação visual no compositor do usuário pendente (sem display neste ambiente; `ydotool` não foi usado, conforme orientação do usuário).

## 4. Pendências

- Confirmar visualmente no Hyprland que os dois cartões do ícone de Cartões aparecem centralizados verticalmente na pílula do seletor.