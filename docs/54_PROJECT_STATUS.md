# Status 54 — script de captura de estados + proibição de ydotool

**Data:** 2027-01-01
**Baseline normativa:** SPEC 3.34 (sem alteração — nenhuma mudança de SPEC/este arquivo é feita neste snapshot além do registro).
**Status:** `scripts/capture_states.py` concluído e validado estaticamente; ydotool **proibido** por ordem do usuário (2027-01-01) — o script existe para o usuário rodar manualmente.

## 1. O que este snapshot registra

- **Script:** `scripts/capture_states.py` captura os 20 estados da interface em `.screenshots/`
  (`--only`, `--dry-run`, `ALI_CAPTURE_DEBUG=1`). Sandbox `XDG_*` em `/tmp` (config/state do
  usuário intocados), `notify-send` + 5 s antes de cada tomada, `grim` por estado, app fechado
  com timeout ao final de cada estado.
- **Correções desta sessão (estáticas):**
  - âncora da engrenagem em `find_gear_center` reescrita (pílula azul → clusters de pixels
    escuros à direita → pico vertical de tinta), com janela de varredura estendida até a borda
    direita da folha (a engrenagem fica encostada no padding direito);
  - `is_active_blue` passa a varrer a faixa da pílula (não só o centro, onde o glifo ativo é claro);
  - estado `17_settings_one_column` usa override de lista: `min_card_width_inches = 30.0`
    (colapsa p/ 1 coluna mesmo com EDID presente) + `min_card_width_fallback_fraction = 0.6`
    (hosts sem EDID).
- **Verificação:** `python3 -m ast`/`ast.parse` OK; `--dry-run` OK; as correções acima foram
  validadas em execuções reais **antes** do ban do ydotool (07/16/17 revisadas por screenshot).
  Nenhuma execução de UI foi feita após a ordem de 2027-01-01.

## 2. Restrições

- **ydotool proibido** (ordem do usuário, 2027-01-01). Nenhuma automação de teclado/mouse do
  agente. Testes de interface são manuais pelo usuário.
- Builds seguem com `CARGO_HOME=/tmp/cargo-home` (cache offline do rev pinado do `rune`).

## 3. Próximo passo

- Usuário roda `python3 scripts/capture_states.py` manualmente quando quiser a bateria de
  screenshots; avaliar por screenshot depois, se pedido.