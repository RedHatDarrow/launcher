# Status 72 — Capturas refeitas com a config padrão (SPEC 3.46)

Data: 2027-01-01 · Branch: `launchos` · SPEC: 3.46

## Contexto

Ordem do usuário: «espaço liberado, termine» — fechar a validação visual (SPEC 16.5)
dos tamanhos padrão novos (STATUS 71) e do corte de bordas dos cartões (STATUS 70),
sempre com a config padrão (`config/default.toml` do repositório) e o script
sancionado `scripts/capture_states.py` (notify-send antes de cada tomada de
controle, timeout por ação, app fechado ao final).

## Bugs do script encontrados e corrigidos

1. **`STATE_TOML` mascarava os defaults**: a camada de sessão do sandbox recebia
   `[interface.icon_sizes] icons=0 cards=128 list=96 settings=96` (valores antigos),
   então os chips de Settings mentiam e os layouts capturavam com o tamanho errado.
   Removido o bloco; a camada de sessão carrega só `view`, `theme` e `grid_mode`.
2. **Calibração do ponteiro instável**: uma execução abriu com `sx=2.064 sy=1.884`
   (lixo de medição) e o clique na engrenagem errou o botão — o estado 07 saiu como
   Icons. Nas execuções seguintes a calibração foi `2.000/2.000` e o clique acertou;
   o loop de verificação (`is_active_blue`) já existe para cobrir isso.

## Capturas (8/8 [OK], crops inspecionados visualmente)

- `01_icons_day` / `04_icons_night`: grade 7 colunas, tiles 128 px (medidos: 128 px
  de largura no dia), centralizada, labels semibold 500.
- `02_cards_day` / `05_cards_night`: cartões 3 colunas com tiles 96 px.
- `03_list_day` / `06_list_night`: linhas largura total com ícones 80 px.
- `07_settings_day` / `08_settings_night`: grade 2 colunas, 6 cartões registráveis
  (Theme, Grid mode + 4 tamanhos), chips **128px/96px/80px/80px** = defaults novos
  (STATUS 71) embutidos; engrenagem ativa em azul; bordas dos cartões finas
  (STATUS 70).

## Verificações

- `python3 scripts/capture_states.py --only 01..08 --notify-each`: 8/8 [OK].
- Crops revisados um a um (sheets + full-res): conformes com SPEC 3.46.
- Config do usuário (`/home/rhd/.config/ali-glass`, `/home/rhd/.local/state/...`)
  intocada: o script usa sandbox XDG em /tmp.
- App fechado ao final de cada bateria; disco com folga (~323 GB livres).

## Pendências

- Nenhuma desta rodada. Gaps de produto permanecem em `docs/RELATORIO_DE_ERROS.md`.