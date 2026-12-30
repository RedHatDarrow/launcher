# Ali Glass — Project Status 23

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.7
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Refinamento do ícone do modo Cartões: de três cartões empilhados para exatamente dois cartões (um sobre o outro), com proporções ajustadas.

---

## 1. Solicitação do usuário

"ficou ruim. tente um ícone com dois cartões um em cima do outro."

A pilha de três retângulos introduzida no Status 22 foi avaliada pelo usuário
como ruim; a solicitação é reduzir para dois cartões empilhados verticalmente.

## 2. O que foi feito

### `src/ui.rs` — `cards_stack`

- A pilha passa a ter **dois** cartões (`children([card(), card()])`) em vez de
  três.
- Proporções reajustadas para o novo número de cartões, mantendo o desenho
  dentro do mesmo envelope de ícone (`icon_font_size = 36`):
  `card_w = 0.72·icon_size`, `card_h = 0.30·icon_size` (antes `0.22`),
  `gap = 0.10·icon_size` (antes `0.11`), raio `0.30·card_h` (antes
  `0.34·card_h`). Cada cartão fica mais alto, lendo melhor como cartão.
- Comment da função atualizado para registrar a decisão (dois cartões com
  altura generosa leem melhor que uma pilha de três).
- Sem mudança de arquitetura: continua desenhado por primitivas do Rune
  (`el().size().radius().fill()` dentro de `col()`), monocromático,
  independente de fonte, herdando a cor/inversão do seletor ativo
  (`mode_icon`/`make_button` inalterados).

### `docs/ALI_GLASS_SPEC.md` — 3.6 → 3.7

- Seção 7.2: o ícone de Cartões passa a ser normatizado como **exatamente dois**
  retângulos arredondados empilhados verticalmente; registra-se que a pilha de
  três cartões foi avaliada e rejeitada por legibilidade.
- Cabeçalho (versão + estado) e histórico (entrada 3.7) atualizados.

## 3. Evidência

| Verificação | Resultado |
|---|---|
| `cargo check` | 0 erros, 0 avisos |
| `cargo test --release` | 35 passed, 0 failed |
| `cargo build --release` | OK — `target/release/ali-glass` reconstruído |

## 4. Pendências

- Nenhuma para este milestone. Confirmação visual final no Hyprland do usuário
  (o botão Cartões do seletor deve mostrar dois cartões empilhados, com a mesma
  cor/inversão dos demais ícones).