# Status 67 — ciclo de tamanho de ícone (32–256) e lápis à esquerda do valor

**Data:** 02/01/2027 · **Branch:** `rune-migration` · **SPEC:** 3.41 → **3.42**

## Alterações pedidas

1. **Intervalos do ciclo de tamanho de ícone (layout Configurações):** os cartões
   de tamanho de ícone (`icons`, `cards`, `list`, `settings`) ciclam agora por
   **Auto + 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256**
   (passo 16), em vez dos 7 presets antigos (64–256, passo 32).
2. **Lápis à esquerda do argumento:** o símbolo de gravação de uma opção
   modificada estava à direita do rótulo de valor, empurrando o argumento para a
   esquerda quando aparecia. Agora o lápis fica **à esquerda do rótulo de valor**,
   que permanece o elemento mais à direita do cartão — o argumento não se move
   quando o marcador aparece ou desaparece.

## Implementação

- `src/main.rs`: `ICON_SIZE_PRESETS` passa de `[f32; 7]` para `[f32; 15]`
  (32–256, passo 16). A lógica do ciclo foi extraída para a função pura
  `next_icon_size(current)`: Auto (`0`) salta para o **primeiro preset (32)** —
  antes saltava fixo para 128, inconsistente com a regra documentada — e, de um
  preset, sobe até 256 e volta para Auto. `State::cycle_icon_size` passa a usar a
  função. Teste novo `icon_size_cycle_steps_through_the_standard_intervals`
  (ciclo completo Auto→32→…→256→Auto, preset fora da série avança para o
  próximo maior, `next_icon_size(256) = 0`).
- `src/ui.rs` (`setting_card`): a ordem dos filhos da linha interna passa a
  `[ícone, coluna de texto, grow(1.0), lápis?, rótulo de valor]` — o rótulo de
  valor é sempre o último filho, logo permanece ancorado à borda direita do
  cartão (o `grow(1.0)` absorve o espaço livre) e não se move com o lápis.
- Nenhum valor de configuração muda: os presets não são chaves de config; o
  ciclo é definido só no código (SPEC 11.6).

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: 81 testes (80 anteriores + 1 novo).
- `cargo build --offline --release`: OK.
- **SPEC 16.5 (screenshot): não verificada visualmente** — a verificação exige
  tomar controle da interface e ydotool é proibido por padrão desde 2027-01-01;
  a mudança é puramente de código (ciclo + ordem dos filhos) sem alteração de
  temas/geometria. Captura via `scripts/capture_states.py` mediante pedido do
  usuário.

## Pendente

- Decisão do usuário sobre capturas de validação visual (SPEC 16.5).