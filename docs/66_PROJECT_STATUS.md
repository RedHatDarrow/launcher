# Snapshot de status 66 — tamanho padrão do título e subtítulo (SPEC 3.41)

**Data:** 02/01/2027 · **Branch:** `launchos` · **Baseline normativa:** SPEC 3.41

## Pedido do usuário

«o tamanho padrão do título e do subtítulo, estão errados. o Título tem que, por padrão,
ter o mesmo tamanho que a string dentro da barra de pesquisa. o subtítulo deve ter 2/3 do
título.»

## Diagnóstico

- O título/subtítulo eram renderizados em **px lógicos fixos** (`heading_title_size = 29.0`,
  `heading_subtitle_size = 14.0`) **sem escala**, enquanto a string da barra de pesquisa
  escala pela regra 4K (`[ui.search].font_size = 16.0` × `ref_scale`). Portanto o título
  nunca igualava o texto da pesquisa em resoluções/escalas diferentes — daí a percepção de
  «errado».
- As chaves existem em `[ui]` (`src/config.rs:250-251`) e alimentam a estimativa de altura do
  cabeçalho (`src/main.rs`). O layout Configurações não expõe essas chaves (só tema, estilo
  de grade e tamanhos de ícone), então não há cartao de Settings a alterar.

## O que mudou

- `src/ui.rs` (`app_header`): título e subtítulo passam a ser renderizados com
  `* scale` — a **mesma regra de escala 4K** da barra de pesquisa
  (`f(base) = base × largura/1920`, clamp 0.5–4). Assim o título vale exatamente
  `16 × scale` = o tamanho da string da pesquisa, em qualquer resolução.
- `config/default.toml`: `heading_title_size = 16.0` (igual a `[ui.search].font_size`) e
  `heading_subtitle_size = 10.67` (**2/3** do título). Continuam configuráveis.
- `src/main.rs`: a estimativa de altura do cabeçalho do primeiro quadro
  (`heading_block`/`pill_height`) usa o mesmo `scale` (novo `let scale = ref_scale(...)`),
  e `app_header` recebe esse `scale` (antes chamava `ref_scale` inline).
- `docs/ALI_GLASS_SPEC.md` 3.40 → **3.41**: tabela de tipografia da seção 7.7 (Título/Subtítulo),
  parágrafo «Tamanho padrão do título e do subtítulo», Estado e histórico.

## Configs do usuário / sessão

- `~/.config/ali-glass/config.toml`: as chaves `heading_title_size`/`heading_subtitle_size`
  estão **comentadas** (exemplos da camada de usuário), então herdam os novos defaults —
  **sem migração necessária**. (Os exemplos comentados ainda mostram os valores antigos
  29.0/14.0; são apenas comentários e não afetam o comportamento.)
- Camada da sessão (`~/.local/state/ali-glass/`): sem chaves de título/subtítulo.

## Verificação

- `cargo check --offline`: 0 erros, 0 avisos.
- `cargo test --offline --release`: **80 passed; 0 failed**.
- `cargo build --offline --release`: OK — `target/release/ali-glass` recompilado.
- **SPEC 16.5 (validação por screenshot):** pendente — há uma instância do usuário em
  execução (`pid 511621`) e o script recusa matar processos do usuário; a IA não toma
  controle da interface sem aval (ydotool proibido desde 2027-01-01). Reportado
  explicitamente como não verificada visualmente nesta sessão.