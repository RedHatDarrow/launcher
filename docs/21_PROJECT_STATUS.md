# Ali Glass — Project Status 21

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.5
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** O backdrop cobre toda a saída, inclusive a barra do Noctalia (zonas exclusivas ignoradas).

---

## 1. Solicitação do usuário

"o layer do background não está acima da barra do noctalia, mas deveria, assim
com o rofi."

## 2. Causa raiz

A superfície layer-shell parava antes da barra porque a barra do Noctalia
reserva uma **zona exclusiva** (36 px na borda inferior) e o mapa de valores
de `exclusive_zone` em `src/main.rs` colapsava o valor negativo configurado
(`-1`, documentado em `config/default.toml` como "ignora zonas exclusivas de
outras superfícies") para `rune::ExclusiveZone::None` — que, na semântica do
Rune, mantém a superfície **livre** das zonas exclusivas das outras superfícies.
A superfície era posicionada dentro da área disponível (sem a faixa da barra),
deixando a barra totalmente visível por cima do backdrop.

O caminho correto é `rune::ExclusiveZone::Ignore`: "Places the overlay at the
true output edges even above panels that reserve space" (doc do próprio Rune,
`overlay/wayland_layer.rs`). O z-order dentro da camada `overlay` não é
controlável pelo protocolo ("ordering within a single layer is undefined",
`wlr-layer-shell-unstable-v1`); a barra e o launcher estão na mesma camada
(`overlay`), e a cobertura total exige ignorar a zona exclusiva, não subir de
camada.

## 3. O que foi feito

### `src/main.rs` (`configured_exclusive_zone`)

- `exclusive_zone > 0` → `ExclusiveZone::Reserve(n)` (inalterado);
- `exclusive_zone < 0` → `ExclusiveZone::Ignore` (**antes:** `None`);
- `exclusive_zone == 0` → `ExclusiveZone::None` (inalterado).

Teste novo `exclusive_zone_maps_negative_to_ignore_and_zero_to_none` cobre os
três ramos com valores explícitos (`-7` → `Ignore`, `0` → `None`, `36` →
`Reserve(36)`) e mensagens de asserção, sem depender dos valores do default.

### `docs/ALI_GLASS_SPEC.md` — 3.4 → 3.5

- Seção 11.3: `exclusive_zone` documenta a semântica dos três casos e a regra
  "valores negativos nunca colapsam para 'nenhuma zona'";
- Resumo normativo: o backdrop cobre toda a saída, inclusive painéis/barras
  que reservam zona exclusiva;
- Histórico + cabeçalho atualizados.

## 4. Evidência

| Verificação | Resultado |
|---|---|
| `cargo check` | 0 erros, 0 avisos |
| `cargo test` | 35 passed, 0 failed — incluindo `exclusive_zone_maps_negative_to_ignore_and_zero_to_none ... ok`; log capturado em `.andorra/verification_test.log` |
| `cargo build --release` | OK — `target/release/ali-glass` (22:16) |
| Fonte independente (compositor, `hyprctl layers`) | Com o launcher aberto: `Layer level 3 (overlay): ... namespace: ali-launcher, xywh: 0 0 3840 2160` — a superfície ocupa a saída inteira, cobre a zona da barra. Com ele fechado: superfície ausente (`.andorra/layers_open.txt` / `layers_closed.txt`). Contraste na mesma listagem: a vizinha `noctalia-notification` está em `576x2108` (evita a zona reservada); `ali-launcher` em altura `2160` (zona ignorada) — efeito direto do mapeamento `Ignore`. `wayland-info` não está instalado nesta máquina. |
| Teste ao vivo (Hyprland real, screenshots passivos) | Antes: média da faixa da barra `[40.6, 42.1, 57.2]` com launcher aberto (barra por cima do backdrop). Depois: `[28.3, 28.7, 36.2]` — a faixa escurece sob o backdrop; com o launcher fechado volta a `[41.0, 42.0, 57.0]`. Faixa central (folha) idêntica antes/depois (0,0% de pixels alterados). |

Ambiente: a suíte roda com `HOME=/home/rhd CARGO_HOME=/home/rhd/.cargo` (cache do
Cargo com o rev pinado do `rune`); o sandbox do verificador não tem rede nem esse
cache, por isso a execução e os logs ficam neste shell.

Observação: o backdrop é translúcido por design (`background.opacity = 0.55`),
então a barra fica escurecida sob ele — igual ao comportamento de um launcher
com fundo translúcido (rofi). Escondê-la por completo exigiria backdrop
opaco, o que é uma decisão de produto separada.

## 5. Pendências

- Nenhuma para este milestone. Confirmação visual final no Hyprland do usuário
  (a verificação acima foi por screenshots passivos, sem injeção de entrada).