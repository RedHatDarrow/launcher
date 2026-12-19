# Ali Glass — Project Status 08

> **Data:** 19/12/2026  
> **SPEC correspondente:** `docs/ALI_GLASS_SPEC.md` — versão 1.9  
> **Etapa geral:** Fase 1 — estabilização da base visual, configuração, instância única, curvas e identidade visual.  
> **Estado desta etapa:** defaults da paleta e temporização de abertura alinhados aos valores escolhidos pelo usuário; cores auxiliares harmonizadas com a folha cinza-clara.

---

## 0. Como usar este documento

Este snapshot complementa `docs/ALI_GLASS_SPEC.md` e os status anteriores. A SPEC define o produto pretendido; este documento registra somente o estado conhecido desta atualização.

Antes de continuar, a próxima IA DEVE conferir o checkout real com `git status`, `git diff` e leitura dos arquivos envolvidos. Não presumir que todos os patches anteriores estão aplicados apenas porque aparecem nos snapshots.

## 1. Resumo desta atualização

O usuário definiu novos valores padrão para o fundo, a folha e a animação. Esses valores foram preservados exatamente. As demais cores da interface foram harmonizadas em torno da folha cinza-clara, mantendo contraste de texto e o azul como cor de seleção/estado ativo.

Nenhum arquivo Rust foi alterado nesta etapa. A implementação de renderização permanece responsável por consumir esses defaults; esta atualização não adiciona blur, vibrancy nem processamento de imagem.

## 2. Valores aprovados e preservados

### 2.1 Backdrop e folha

| Elemento | Cor | Opacidade |
|---|---|---:|
| Backdrop | `#000000` | `0.01` |
| Folha | `#e4e7eC` | `0.95` |

O backdrop preto a 1% é praticamente transparente e evita a película branca que poderia clarear o desktop. A folha quase opaca é o principal plano visual.

### 2.2 Animação

| Parâmetro | Valor |
|---|---:|
| `backdrop_fade_ms` | `750` |
| `sheet_delay_ms` | `250` |
| `sheet_growth_ms` | `500` |
| `sheet_initial_scale` | `0.85` |
| `sheet_settle_start_scale` | `0.95` |
| `sheet_initial_vertical_offset_percent` | `25.0` |
| `content_follows_sheet_opacity` | `true` |

Curvas preservadas:

```toml
[animation.curves]
backdrop_fade = [0.215, 0.61, 0.355, 1.0]
sheet_scale = [0.85, 0.09, 0.15, 0.91]
sheet_position = [0.85, 0.09, 0.15, 0.91]
```

### 2.3 Cores auxiliares harmonizadas

| Elemento | Cor | Opacidade |
|---|---|---:|
| Borda da folha | `#FFFFFF` | `0.72` |
| Brilho superior | `#FFFFFF` | `0.38` |
| Sombra | `#000000` | `0.014` por camada |
| Texto primário | `#25292F` | `1.0` |
| Texto secundário | `#5B6470` | `1.0` |
| Fundo da pesquisa | `#FFFFFF` | `0.52` |
| Borda da pesquisa | `#FFFFFF` | `0.82` |
| Seleção da pesquisa | `#0A84FF` | `0.24` |
| Modo ativo | `#0A84FF` | `0.84` |
| Modo inativo | `#687382` | `0.12` |
| Modo hover | `#FFFFFF` | `0.56` |
| Borda de controles | `#FFFFFF` | `0.72` |
| Borda de ícones | `#FFFFFF` | `0.68` |
| Superfície de cartões | `#FFFFFF` | `0.42` |
| Superfície de lista | `#FFFFFF` | `0.48` |
| Bordas de cartões/lista | `#FFFFFF` | `0.78` |

O cinza da folha é `#e4e7eC`, exatamente como informado pelo usuário. Os valores auxiliares são harmonização visual proposta nesta etapa, não cores oficiais de Apple, KDE ou Cutefish.

## 3. Arquivos desta atualização

| Arquivo | Estado | Alteração |
|---|---|---|
| `config/default.toml` | **MODIFICADO** | Atualiza os valores de cor/opacidade do backdrop, folha e elementos auxiliares; atualiza timings da animação. |
| `docs/ALI_GLASS_SPEC.md` | **MODIFICADO** | Incrementa a SPEC para versão 1.9 e sincroniza requisitos, tabelas e critérios de aceitação com os valores aprovados. |
| `docs/08_PROJECT_STATUS.md` | **NOVO** | Registra este snapshot. |

Nenhum arquivo Rust, dependência, lockfile, configuração pessoal ou configuração Hyprland foi alterado.

## 4. Configuração pessoal existente

O arquivo `config/default.toml` fornece os valores padrão incorporados ao aplicativo. Se o usuário já possuir `~/.config/ali-glass/config.toml` (ou `$XDG_CONFIG_HOME/ali-glass/config.toml`), valores explicitamente definidos nele podem prevalecer sobre os defaults.

Para ver a nova paleta, conferir o TOML pessoal e atualizar apenas os campos desejados. Não apagar nem sobrescrever a configuração pessoal automaticamente.

## 5. Blur e vibrancy

Esta atualização não implementa blur nem vibrancy. Esses efeitos pertencem ao compositor Hyprland. `decoration.blur.vibrancy` é uma opção global do blur; as regras de layer podem selecionar blur por namespace e filtrar regiões por alpha, mas não fornecem vibrancy exclusivo por layer.

Com backdrop em alpha `0.01` e folha em alpha `0.95`, o limiar `ignore_alpha = 0.03` é a proposta documentada para deixar o backdrop fora do blur e permitir blur na folha. Isso ainda precisa ser testado visualmente no Hyprland.

## 6. Validação desta etapa

- [x] Valores exatos fornecidos para backdrop e folha inseridos em `config/default.toml`.
- [x] Valores de animação e curvas fornecidos pelo usuário preservados.
- [x] Cores auxiliares harmonizadas com a superfície `#e4e7eC`.
- [x] `config/default.toml` parseado com `tomllib` sem erro.
- [x] SPEC sincronizada para versão 1.9.
- [ ] `cargo check` após aplicação no checkout real.
- [ ] `cargo test` após aplicação no checkout real.
- [ ] `cargo build --release` após incorporação dos novos defaults.
- [ ] Inspeção visual no Hyprland sobre wallpapers claros e escuros.
- [ ] Conferir/atualizar o TOML pessoal, caso já exista.
- [ ] Testar `ignore_alpha = 0.03` com backdrop `0.01` e folha `0.95`.

Nenhuma compilação, teste Rust ou inspeção visual foi executada nesta etapa. Não marcar a implementação visual como validada até os testes reais.

## 7. Próximas ações

1. Aplicar o ZIP desta entrega e revisar `git diff`.
2. Conferir os campos equivalentes no TOML pessoal e atualizá-los sem perder outras preferências.
3. Executar `cargo check`, `cargo test` e `cargo build --release`.
4. Abrir o launcher no Hyprland e avaliar a aparência real da folha e dos controles.
5. Testar a regra de blur filtrada por alpha; decidir separadamente sobre vibrancy global.
6. Registrar o resultado visual e os testes no próximo snapshot, sem antecipar validações.

---

## 8. Continuidade documental

- `docs/ALI_GLASS_SPEC.md` é a especificação completa e normativa do produto.
- Este arquivo é o snapshot de estado mais recente nesta etapa.
- O próximo snapshot, após uma etapa significativa, será `docs/09_PROJECT_STATUS.md`.
- Preservar os snapshots anteriores.
- A entrega deve continuar sendo um único ZIP, contendo apenas arquivos novos/modificados e caminhos relativos preservados.
