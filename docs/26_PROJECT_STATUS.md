# Status 26 — Correção da migração de configuração (restauração dos valores do backup)

**Data:** 2026-12-30
**Escopo:** apenas os arquivos de configuração do usuário em
`/home/rhd/.config/ali-glass/`. Nenhum arquivo do repositório foi alterado
(código, `config/default.toml` e temas embutidos permanecem como no Status 25).

## Contexto

A migração para o formato enxuto (Status 25) gravou no `config.toml` do usuário
seis chaves que **não existem no schema** do `src/config.rs`:

| Chave inválida (gravada) | Chave correta do schema |
| --- | --- |
| `layout.preserve_aspect` | `layout.preserve_screen_aspect_ratio` |
| `animation.sheet_settle_scale` | `animation.sheet_settle_start_scale` |
| `animation.sheet_settle_y_offset` | `animation.sheet_initial_vertical_offset_percent` |
| `animation.backdrop_fade_curve = "smoothstep"` | `[animation.curves].backdrop_fade` (Bézier) |
| `animation.sheet_growth_curve = "smoothstep"` | `[animation.curves].sheet_scale` (Bézier) |
| `animation.settle_curve = "gentle_out"` | `[animation.curves].sheet_position` (Bézier) |

Como o schema usa `#[serde(deny_unknown_fields)]`, o `AppConfig::load_or_create()`
retornava erro e o `main.rs` caía nos **defaults embutidos**
(`"Using embedded defaults without overwriting the config file."`). O usuário via
os tamanhos padrão (ex.: `ui.icons.icon_size = 72.0`) em vez dos seus valores
antigos (`128.0`) — daí a impressão de que "os tamanhos de ícones foram
modificados".

Além das chaves inválidas, a migração anterior havia alterado dois textos sem
pedido (`ui.empty_state_text` e `ui.subtitle`).

## Correção aplicada

1. **Backup prévio:** `config.toml` atual (quebrado) copiado para
   `config.toml.bak.20261230-014859`. O backup original da migração
   (`config.toml.bak.20261230-013344`) e o `config.toml.old` (19/12) foram
   preservados intactos.
2. **`config.toml` reconstruído** a partir do backup `bak.20261230-013344` com as
   chaves corretas do schema:
   - `preserve_screen_aspect_ratio = true`;
   - `sheet_settle_start_scale = 0.95`;
   - `sheet_initial_vertical_offset_percent = 25.0`;
   - `[animation.curves]` com as curvas Bézier do backup
     (`backdrop_fade = [0.215, 0.61, 0.355, 1.0]`,
     `sheet_scale = [0.85, 0.09, 0.15, 0.91]`,
     `sheet_position = [0.85, 0.09, 0.15, 0.91]`);
   - `[window_fallback]` completo (enabled/fullscreen/decorations/transparent/
     resizable) — valores do backup, idênticos aos defaults;
   - `ui.empty_state_text = "No applications found"` e
     `ui.subtitle = "Your library"` restaurados do backup;
   - todos os demais valores (tamanhos de ícone `128/128/96/38`, colunas
     `14/6`, espaçamentos, raios, tema `day`) já conferiam 1:1 com o backup e
     foram mantidos.
3. **Temas:** `theme_day.toml` e `theme_night.toml` permanecem como no Status 25
   (cores/opacidades conferidas 1:1 com o backup; nenhuma mudança).

## Verificação (executada nesta sessão)

- `python3` + `tomllib`: o config novo é válido e **todas** as chaves do backup
  presentes no schema mantêm o mesmo valor; nenhuma chave fora do schema.
- Binário real `target/release/ali-glass` com `XDG_CONFIG_HOME` temporário
  contendo o config novo: carregou **sem** a mensagem
  `"Using embedded defaults"` — falhou apenas ao conectar ao compositor
  (esperado em ambiente sem display), confirmando que o load foi aceito.
- Permissões mantidas: `config.toml` `0600`, diretório `0700`.

## Pendências

- Confirmação visual no Hyprland do usuário (tamanhos de ícone restored:
  `icon_size = 128.0` no layout Icons, `128.0` em Cards, `96.0` em List).