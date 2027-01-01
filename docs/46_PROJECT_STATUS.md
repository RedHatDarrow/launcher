# Status 46 — Verificação visual dos quatro layouts (sessão de screenshots)

**Data:** 2027-01-01 · **Spec normativa:** 3.28 (sem alterações nesta rodada) · **Build:** release, sem logs de depuração

## 1. Objeto desta rodada

Avaliar visualmente o app em execução (screenshots no Hyprland do usuário, com
`notify-send` + espera de 5 s antes de assumir a interface e `timeout` para o app
fechar sozinho ao final), comparando os quatro layouts com as referências
`docs/LAUNCHOS_UI_REFERENCE.md` e `docs/LAUNCHOS_UI_REFERENCE_4K.md`, e resolver a
suspeita de que os atalhos Alt+1..4 não trocavam o layout.

## 2. Causa raiz da "falha" dos atalhos

Não havia defeito no app: o **harness de teste** usava keycodes errados. O ydotool
emprega keycodes evdev, onde `57` é **RightAlt** (os dígitos `1..4` são `2..5`).
As baterias anteriores enviavam `Alt+RightAlt` e `Alt+Super`, combinações que
`layout_chord` rejeita corretamente (`mods.logo`/char não dígito). Um log temporário
em `handle_chord` confirmou os eventos recebidos:

- envio errado: `key=Text(" ") mods=alt` e `key=Function(1) mods=alt`;
- envio correto (`56:1 3:1 3:0 56:0` etc.): `key=Text("2"/"3"/"4"/"1") mods=alt`.

O log temporário foi removido após o diagnóstico e o binário release recompilado.

## 3. Evidência visual (screenshots 40–44, 4K, tema night)

- `40_cards.png` — Alt+2 troca para **Cards**: grade de cartões 6 colunas, tile com
  gradiente, título + descrição, seletor de modo com o segundo ícone ativo (azul).
- `42_settings.png` — Alt+4 troca para **Settings**: grade de cartões 2 colunas,
  chips de valor ancorados à direita respeitando o padding do cartão, cartão de
  tema presente, engrenagem ativa no seletor.
- `43_icons.png` / `20..21_icons.png` — Alt+1 volta para **Icons**: grade 8 colunas
  auto-dimensionada, rótulos semibold, pílula de busca com lupa e botão "…".
- `41_list.png` — Alt+3 troca para **List** (linhas com tile + texto).
- `44_hover.png` — hover sobre tile: sem reflow de vizinhos (escala só de pintura);
  o ponto do cursor caiu entre linhas, então o efeito de hover em si não ficou
  capturado nesta bateria (pendência menor, sem impacto em layout).

Conflito conhecido e aceito: no modo `scroll` a última linha visível é cortada na
borda da folha porque o conteúdo continua abaixo (comportamento de rolagem); o modo
`pages` pagina e ajusta a altura à área disponível, como na referência.

## 4. Procedimento de teste adotado (regra do usuário)

1. `notify-send` avisando que a interface será assumida;
2. espera de **5 s**;
3. disparo do teste como um todo (`timeout --signal=TERM` + `kill` determinístico);
4. app fechado ao final (`pgrep` confirmando `APP_CLOSED`).

Screenshots gravados em `.screenshots/` (20–44 desta rodada).

## 5. Verificações desta rodada

- `cargo test --release`: 70/70 (suite completa, sem logs de depuração);
- `cargo build --release`: OK, binário `target/release/ali-glass` mais novo que as fontes;
- troca de layout por Alt+1..4 confirmada visualmente nos quatro layouts;
- fechamento automático do app ao final de cada bateria confirmado por `pgrep`.

## 6. Pendências

- Captura visual dedicada do efeito de hover em um tile (opcional);
- confirmação pelo usuário no Hyprland das baterias acima.