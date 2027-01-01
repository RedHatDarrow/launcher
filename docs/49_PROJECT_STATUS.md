# Status 49 — tamanho de ícone de Configurações é autoritativo na grade de Ícones

> **Tipo de documento:** snapshot de progresso (ver `docs/WHAT.md`).
> **Baseline normativa:** `docs/ALI_GLASS_SPEC.md` 3.31 (seção 7.2).
> **Data:** 01/01/2027.

## 1. Pedido

O usuário relatou que **o tamanho dos ícones do layout Ícones não muda quando o tamanho é
modificado no layout Configurações**.

## 2. Diagnóstico

`fit_icon_size` (src/ui.rs) derivava o tamanho automático pela largura utilizável
(`columns × PITCH_H_FACTOR`) e usava o valor configurado **apenas como teto**
(`width_fit.min(configured)`). Na tela do usuário o tamanho automático já era menor que todos
os presets (64–256), então ciclar o tamanho em Configurações atualizava o rótulo do cartão e o
estado da sessão, mas os ícones continuavam renderizados no tamanho automático — a configuração
parecia não fazer nada.

## 3. Implementação

- `fit_icon_size` agora retorna `(ícone, colunas)` e trata o valor configurado como
  **autoritativo**: `icon_size > 0` é o tamanho renderizado (com clamp), e a contagem de colunas
  se reduz para `usable_width / (ícone × PITCH_H_FACTOR)` (mínimo 1) para que a grade nunca
  extrapole a folha — a grade se realinha em torno do tamanho escolhido.
- `icon_size = 0` mantém o comportamento automático (proporções da referência, todas as colunas
  configuradas).
- O modo `pages` continua limitando o tamanho pela altura da página (`rows × PITCH_V_FACTOR` +
  reserva do indicador), garantindo que a página caiba na viewport.
- `icons_view` usa as colunas efetivas no recorte (`chunks`) e na paginação (`paginate`).
- Nenhum caminho de cartões/lista/configurações é afetado (esses layouts já aplicavam o tamanho
  configurado diretamente).

## 4. Escopo preservado

- Nenhuma chave de configuração nova; temas, estado da sessão, atalhos e geometria inalterados.
- O cartão do layout Configurações continua exibindo o preset escolhido (agora fiel ao que é
  renderizado) e persistindo a escolha (`state.toml`).

## 5. Verificação registrada

- `cargo check`: 0 erros, 0 avisos.
- `cargo test --release`: 71/71 passaram (o teste de ajuste foi reescrito como
  `fit_icon_size_configured_size_drives_grid_and_columns_shrink`: tamanho configurado é
  renderizado, colunas encolhem para caber, automático mantém colunas, `pages` limita pela
  altura, piso mínimo, largura degenerada preserva colunas).
- `cargo build --release`: OK.

## 6. Verificação visual (Hyprland do usuário)

Protocolo do usuário seguido: aviso via `notify-send` + espera de 5 s antes de tomar a
interface, execuções com `timeout` (app fechado após o uso) e `state.toml` original restaurado.
Screenshots em `/tmp/ali_icons_64.png` e `/tmp/ali_icons_256.png` (monitor 3840×2160):

- `icons = 64`: grade de 8 colunas com ícones pequenos, rolagem contínua.
- `icons = 256`: ícones grandes renderizados exatamente no preset, grade re-alinhada para
  4 colunas (largura utilizável ÷ pitch), centralizada na folha, sem extrapolar.

O tamanho configurado passa a ser visível na grade — o bug relatado está resolvido.
