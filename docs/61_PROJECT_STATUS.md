# 61 — Status do projeto: analisador de screenshots + relatório de estados

Data: 2027-01-01 · Baseline normativa: SPEC 3.38 (`docs/ALI_GLASS_SPEC.md`)

## O que foi entregue

1. **`scripts/analyze_screenshots.py`** — lê, um por um, os screenshots de
   `.screenshots/` (nomes e estados declarados em `scripts/capture_states.toml`),
   interpreta o estado visual atual do programa em cada captura e gera o
   relatório abaixo. Leitura pura de pixels (PIL); nunca controla a interface.
   - Medições por estado: resolução, cor do fundo, bbox/tamanho/cor da folha
     (geometria normativa 80% central, SPEC 5.4, com sanidade de cor do tema),
     tema inferido, bbox/centragem/tinta da barra de pesquisa (pílula), modo
     ativo do seletor (pílula azul `#0A84FF` mapeada aos 4 slots), itens/
     linhas/colunas da camada de apresentação (tiles quadrados de forte
     diferença contra a folha; lista = linhas), chip âmbar de modificação em
     Settings, pontos de paginação + página ativa, hover em tile e tinta do
     balão de tooltip.
   - `--list`, `--only`, `--states-file`, `--outdir`, `--out`.
2. **`docs/RELATORIO_ESTADOS_ATUAIS.md`** — relatório gerado: por estado, tabela
   de medições observadas + juízo de convergência contra o estado esperado do
   arquivo de dados, e tabela-resumo final. Serve de linha de base para
   comparar SPEC e referências LaunchOS em futuras melhorias.

## Como usar

```sh
python3 scripts/analyze_screenshots.py            # gera docs/RELATORIO_ESTADOS_ATUAIS.md
python3 scripts/analyze_screenshots.py --list     # estados do arquivo de dados
python3 scripts/analyze_screenshots.py --only 01_icons_day 07_settings_day
```

Novo screenshot novo estado: adicionar bloco em `capture_states.toml` +
`capture_states.py`; o analisador passa a cobri-lo automaticamente.

## Verificação nesta sessão

- `python3 -m py_compile scripts/analyze_screenshots.py`: OK.
- `python3 scripts/analyze_screenshots.py`: exit 0; relatório com os 20 estados.
- Convergência: 0 ✗ (tema, layout, texto na busca, paginação/página ativa e
  chip âmbar conferem em todos os estados).
- Leitura de tiles confere com os defaults do repositório: ícones 5×7
  (`columns=7 rows=5`), cartões 3 colunas, Settings 2 colunas, páginas 3
  (100 apps / 35 por página), Settings em 1 coluna com override.

## Limitações honestas

- Contagens são do que está **visível** na área rolável/página capturada
  (scroll e paginação mostram subconjuntos da biblioteca de demonstração);
  fragmentos de sombra podem somar ±1 em alguns estados.
- O relatório descreve o que os pixels mostram; juízos normativos (SPEC 7.x,
  referências LaunchOS) continuam sendo comparação humana/IA sobre o
  relatório, não automáticos.
- Nenhuma captura foi refeita nesta sessão (ydotool proibido por orientação
  desde 2027-01-01); o analisador consome os 20 PNGs existentes.