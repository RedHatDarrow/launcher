# Relatório de estados atuais — linha de base para comparação com a SPEC

- Gerado por `scripts/analyze_screenshots.py` em 2027-01-01 15:46.
- Baseline de especificação: **3.38** (`docs/ALI_GLASS_SPEC.md`).
- Estados declarados em `scripts/capture_states.toml`; capturas em `.screenshots/`.
- Referências visuais: `docs/LAUNCHOS_UI_REFERENCE.md` / `..._4K.md` e SPEC 7.x.

Cada estado descreve o estado **observado** (medições de pixel) e o estado **esperado**
(declarado no arquivo de dados). A tabela de convergência no fim resume os juízos.

---

## 01_icons_day

- Arquivo: `01_icons_day.png` (3331 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#E4E7EC` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓

---

## 02_cards_day

- Arquivo: `02_cards_day.png` (3377 KiB).
- **Esperado:** view=`cards` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#E4E7EC` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | cards (idx 1, x 3001.5) |
| Apresentação: itens visíveis | 21 |
| Apresentação: linhas visíveis | 7 |
| Apresentação: colunas (mín/máx) | 3 / 3 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='cards' observado='cards' ✓

---

## 03_list_day

- Arquivo: `03_list_day.png` (4526 KiB).
- **Esperado:** view=`list` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#E4E7EC` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | list (idx 2, x 3061.5) |
| Apresentação: itens visíveis | 9 |
| Apresentação: linhas visíveis | 9 |
| Apresentação: colunas (mín/máx) | 1 / 1 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='list' observado='list' ✓

---

## 04_icons_night

- Arquivo: `04_icons_night.png` (3628 KiB).
- **Esperado:** view=`icons` tema=`night` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#272B30` |
| Tema inferido | night |
| Barra de pesquisa bbox | (0, 216, 3836, 472) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 6547 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |

**Convergência:** tema esperado='night' observado='night' ✓; layout esperado='icons' observado='icons' ✓

---

## 05_cards_night

- Arquivo: `05_cards_night.png` (3538 KiB).
- **Esperado:** view=`cards` tema=`night` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#202329` |
| Tema inferido | night |
| Barra de pesquisa bbox | (0, 216, 3836, 472) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 6596 / sim |
| Seletor: modo ativo (pílula azul) | cards (idx 1, x 3001.5) |
| Apresentação: itens visíveis | 12 |
| Apresentação: linhas visíveis | 6 |
| Apresentação: colunas (mín/máx) | 1 / 3 |

**Convergência:** tema esperado='night' observado='night' ✓; layout esperado='cards' observado='cards' ✓

---

## 06_list_night

- Arquivo: `06_list_night.png` (4420 KiB).
- **Esperado:** view=`list` tema=`night` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#202329` |
| Tema inferido | night |
| Barra de pesquisa bbox | (0, 216, 3836, 688) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 12493 / sim |
| Seletor: modo ativo (pílula azul) | list (idx 2, x 3061.5) |
| Apresentação: itens visíveis | 0 |
| Apresentação: linhas visíveis | 0 |
| Apresentação: colunas (mín/máx) | 1 / 1 |

**Convergência:** tema esperado='night' observado='night' ✓; layout esperado='list' observado='list' ✓

---

## 07_settings_day

- Arquivo: `07_settings_day.png` (3291 KiB).
- **Esperado:** view=`settings` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE5` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 83 / sim |
| Seletor: modo ativo (pílula azul) | settings (idx 3, x 3121.5) |
| Apresentação: itens visíveis | 6 |
| Apresentação: linhas visíveis | 3 |
| Apresentação: colunas (mín/máx) | 2 / 2 |
| Settings: chip âmbar (px) / há modificados | 0 / não |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='settings' observado='settings' ✓; chip âmbar (modificados) esperado='≥0' observado=0 ✓

---

## 08_settings_night

- Arquivo: `08_settings_night.png` (3548 KiB).
- **Esperado:** view=`settings` tema=`night` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#202329` |
| Tema inferido | night |
| Barra de pesquisa bbox | (0, 216, 3836, 688) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 13400 / sim |
| Seletor: modo ativo (pílula azul) | settings (idx 3, x 3121.5) |
| Apresentação: itens visíveis | 0 |
| Apresentação: linhas visíveis | 0 |
| Apresentação: colunas (mín/máx) | 0 / 0 |
| Settings: chip âmbar (px) / há modificados | 0 / não |

**Convergência:** tema esperado='night' observado='night' ✓; layout esperado='settings' observado='settings' ✓; chip âmbar (modificados) esperado='≥0' observado=0 ✓

---

## 09_search_filtered

- Arquivo: `09_search_filtered.png` (2832 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll` type=`ma…`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 36 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 4 |
| Apresentação: linhas visíveis | 1 |
| Apresentação: colunas (mín/máx) | 4 / 4 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; texto na busca esperado=True observado=True ✓

---

## 10_search_empty

- Arquivo: `10_search_empty.png` (2757 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll` type=`xyzyqwvzk…`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 52 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 0 |
| Apresentação: linhas visíveis | 0 |
| Apresentação: colunas (mín/máx) | 0 / 0 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; texto na busca esperado=True observado=True ✓

---

## 11_search_longtext

- Arquivo: `11_search_longtext.png` (2787 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll` type=`texto muito longo para e…`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 216 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 0 |
| Apresentação: linhas visíveis | 0 |
| Apresentação: colunas (mín/máx) | 0 / 0 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; texto na busca esperado=True observado=True ✓

---

## 12_icons_pages_p1

- Arquivo: `12_icons_pages_p1.png` (3488 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`pages`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |
| Paginação: pontos / página ativa | 3 / 0 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; pontos de página esperado='>0' observado=3 ✓

---

## 13_icons_pages_p2

- Arquivo: `13_icons_pages_p2.png` (3535 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`pages`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D1DBEC` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |
| Paginação: pontos / página ativa | 3 / 1 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; pontos de página esperado='>0' observado=3 ✓; página ativa esperado=1 observado=1 ✓

---

## 14_icons_pages_p3

- Arquivo: `14_icons_pages_p3.png` (3468 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`pages`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 83 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 31 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 3 / 7 |
| Paginação: pontos / página ativa | 3 / 2 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; pontos de página esperado='>0' observado=3 ✓; página ativa esperado=2 observado=2 ✓

---

## 15_hover_tile

- Arquivo: `15_hover_tile.png` (3638 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |
| Hover tile: delta luminância / detectado | 41.1 / sim |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓

---

## 16_mode_tooltip

- Arquivo: `16_mode_tooltip.png` (3721 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 83 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |
| Tooltip: tinta acima do seletor (px) | 577 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓

---

## 17_settings_one_column

- Arquivo: `17_settings_one_column.png` (4196 KiB).
- **Esperado:** view=`settings` tema=`day` grid=`scroll`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 83 / sim |
| Seletor: modo ativo (pílula azul) | settings (idx 3, x 3121.5) |
| Apresentação: itens visíveis | 6 |
| Apresentação: linhas visíveis | 6 |
| Apresentação: colunas (mín/máx) | 1 / 1 |
| Settings: chip âmbar (px) / há modificados | 0 / não |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='settings' observado='settings' ✓; chip âmbar (modificados) esperado='≥0' observado=0 ✓

---

## 18_search_cards

- Arquivo: `18_search_cards.png` (3041 KiB).
- **Esperado:** view=`cards` tema=`day` grid=`scroll` type=`ma…`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 36 / sim |
| Seletor: modo ativo (pílula azul) | cards (idx 1, x 3001.5) |
| Apresentação: itens visíveis | 4 |
| Apresentação: linhas visíveis | 2 |
| Apresentação: colunas (mín/máx) | 1 / 3 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='cards' observado='cards' ✓; texto na busca esperado=True observado=True ✓

---

## 19_search_list

- Arquivo: `19_search_list.png` (3765 KiB).
- **Esperado:** view=`list` tema=`day` grid=`scroll` type=`ma…`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 36 / sim |
| Seletor: modo ativo (pílula azul) | list (idx 2, x 3061.5) |
| Apresentação: itens visíveis | 4 |
| Apresentação: linhas visíveis | 4 |
| Apresentação: colunas (mín/máx) | 1 / 1 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='list' observado='list' ✓; texto na busca esperado=True observado=True ✓

---

## 20_dots_hover

- Arquivo: `20_dots_hover.png` (3616 KiB).
- **Esperado:** view=`icons` tema=`day` grid=`pages`

| Objeto | Medida observada |
| --- | --- |
| Resolução da captura | (3840, 2160) |
| Fundo (canto mediano) | `#D6DEEF` |
| Folha bbox (x0,y0,x1,y1) | (384, 216, 3456, 1944) |
| Folha tamanho (w×h) | (3072, 1728) |
| Folha cor mediana | `#DDDFE4` |
| Tema inferido | day |
| Barra de pesquisa bbox | (1576, 388, 2256, 468) |
| Pesquisa centrada (frac x) | 0.499 |
| Pesquisa tinta (px) / texto | 86 / sim |
| Seletor: modo ativo (pílula azul) | icons (idx 0, x 2941.5) |
| Apresentação: itens visíveis | 35 |
| Apresentação: linhas visíveis | 5 |
| Apresentação: colunas (mín/máx) | 7 / 7 |
| Paginação: pontos / página ativa | 3 / 0 |

**Convergência:** tema esperado='day' observado='day' ✓; layout esperado='icons' observado='icons' ✓; pontos de página esperado='>0' observado=3 ✓

---

## Tabela de convergência

| Estado | Tema obs. | Layout obs. | Itens visíveis | Status |
| --- | --- | --- | --- | --- |
| 01_icons_day | day | icons | 35 | ✓ |
| 02_cards_day | day | cards | 21 | ✓ |
| 03_list_day | day | list | 9 | ✓ |
| 04_icons_night | night | icons | 35 | ✓ |
| 05_cards_night | night | cards | 12 | ✓ |
| 06_list_night | night | list | 0 | ✓ |
| 07_settings_day | day | settings | 6 | ✓ |
| 08_settings_night | night | settings | 0 | ✓ |
| 09_search_filtered | day | icons | 4 | ✓ |
| 10_search_empty | day | icons | 0 | ✓ |
| 11_search_longtext | day | icons | 0 | ✓ |
| 12_icons_pages_p1 | day | icons | 35 | ✓ |
| 13_icons_pages_p2 | day | icons | 35 | ✓ |
| 14_icons_pages_p3 | day | icons | 31 | ✓ |
| 15_hover_tile | day | icons | 35 | ✓ |
| 16_mode_tooltip | day | icons | 35 | ✓ |
| 17_settings_one_column | day | settings | 6 | ✓ |
| 18_search_cards | day | cards | 4 | ✓ |
| 19_search_list | day | list | 4 | ✓ |
| 20_dots_hover | day | icons | 35 | ✓ |

Obs.: “itens visíveis” conta apenas o que cabe na área rolável visível; páginas e
scroll mostram subconjuntos da biblioteca de demonstração (100 apps).
