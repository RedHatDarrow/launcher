# Ali Glass — Project Status 17

> **Data:** 29/12/2026
> **SPEC:** `docs/ALI_GLASS_SPEC.md` — versão 3.2
> **Fase:** Fase 1 — fundação visual e arquitetura de composição por camadas.
> **Milestone:** Atalhos de layout (Alt+1..4, Ctrl+,) compilados no binário e disponíveis para teste.

---

## 1. Relatório do usuário

"os atalhos não estão funcionando".

## 2. Causa raiz

O código dos atalhos (STATUS 16) foi escrito em `src/main.rs` às 09:18, mas o
binário release em `target/release/ali-glass` era de 09:08 — **anterior** ao
código. O STATUS 16 já registrava que o build estava bloqueado (fetch da rev
pinada do `rune` falhava no ambiente anterior). Ou seja: o usuário executava um
binário que não continha `layout_chord`/`handle_chord`. Não havia defeito no
código dos atalhos; faltava apenas compilar.

## 3. O que foi feito neste incremento

Nenhuma alteração de código. apenas reconstrução e verificação:

- `cargo check`: 0 erros, 0 avisos (a rev pinada do `rune` foi buscada com sucesso
  neste ambiente — o bloqueio de fetch do STATUS 16 não se reproduz aqui).
- `cargo test --release`: **28/28** passaram.
- `cargo build --release`: OK — novo binário `target/release/ali-glass`
  (09:30, posterior ao código dos atalhos em 09:18).
- Verificado que não há processo `ali-glass` órfão segurando o lock de
  instância única antes do teste do usuário.

## 4. Evidência e limites

- **Compilado:** sim (check + build + testes, acima).
- **Testado em runtime (Hyprland):** pendente — requer interação do usuário.
  Por orientação do usuário, `ydotool` não foi usado sem aviso prévio.
- Risco residual registrado: o mapeamento Rune→xkb de `Alt+1..4` e `Ctrl+,`
  (`Key::Text` + `mods.alt`/`mods.ctrl`) foi verificado apenas por compilação
  contra a API do rev pinado; se algum acorde não trocar o layout no Hyprland, o
  próximo passo é instrumentar `layout_chord` (log temporário das teclas
  recebidas) para capturar a representation real do evento.

## 5. Próximas tarefas (ordem de prioridade)

1. **Usuário testar no Hyprland:** `Alt+1`..`Alt+4` e `Ctrl+,` trocam o layout;
   subtítulo e ícone do seletor acompanham.
2. Se algum acorde falhar: instrumentar `on_key_preview` para logar `Key`/`Mods`
   recebidos e ajustar `layout_chord`.
3. Itens remanescentes dos STATUS 14/15/16 (opacidade pós-composição de grupo,
   evidência visual headless).

## 6. Fonte de verdade atual

- Requisitos normativos: `docs/ALI_GLASS_SPEC.md` versão **3.2**.
- Snapshot de implementação mais recente: `docs/17_PROJECT_STATUS.md`.
- Build verde: **verificado neste ambiente** (STATUS 17, §3).
- Branch de trabalho: `rune-migration` (repositório git local sem histórico
  acessível no momento da escrita; `.git` vazio).