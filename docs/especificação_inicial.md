* O aplicativo será construido em rust.

* Deve usar as bibliotecas mais conhecidas e eficientes do rust.

* Deve ser otimizado para performance/suavidade de animações através de uma biblioca com acelerão de gpu(me ajuda a escolher uma).

* Use o projeto 'Ali' como base, mas não é necessário manter o código legado.

* O objetivo é criar um lançador de aplicativos muito parecido ao do macos. Com adição de pastas/grupos de aplicativos(parecido com o do lançador da sansung no android).

* Não sabendo o que fazer, se inspire/imite o lançador do macos que vc me mostrou.

1. ele deve ser um layer do hyprland, mas se não conseguir use uma janela.
2. será composto de duas camadas: o fundo/background; e a folha/launcher.
3. o fundo corresponderá a uma cor neutra(use o mesmo que se usa no macos atual). a cor deve ter uma transparência que deixe ver a área de trabalho/fundo levemente.(faça o mesmo que no macos atual). O fundo deve cobrir toda a tela.
4. sobre o fundo vai a "folha". A folha tem cantos arrendondados. Use o mesmo algorítimo para arrendondar os cantos que é usado no macos atual.
5. A folha deve abrir no centro da tela e ter o mesmo proporção/aspect ratio da tela em que abrir. Deve abrir sempre na tela focada atualmente.
6. Deve corresponder a 80% da largura e da altura da tela atual. No entanto, deve ter um máximo de comprimento e largura, para telas extremamente grandes mas mantendo a proporção. Esse máximo deve ser discutido, pois não sei como fazer.
7. O fundo deve abrir com uma animação suave de fading. Logo depois do fundo começar a se materializar, talvez uns 200 milisegundos, a animação que mostra a folha começará.
8. A animação da folha deve crescer vinda do fundo mas já iniciando a partir de 85% de seu tamanho final. ela deve estar começar com seu centro deslocado 15% para baixo do centro. quando o tamanho tiver 95% do tamanho final, a folha se delocará para o centro nos últimos 5% do crescimento do tamanho. o objetivo é fazer uma tty(0.51.1)animação que dá a sensação de algo que vem de trás e desliza levemente para o centro da tela.
  9. a folha terá 10% de seu tamanho como espaçamento interno/padding. o padding formará um quickshell:overview.*retângulo virtual interno dentro da folha. dentro desse retângulo virtual que deve ser inserido os elementos da interface de amostra de programas.
10. essa interface de amostra será de 3 tipos a escolha o usuário: ícones, cartões, e por fim, lista.

Depois de terminarmos essa parte continuaremos.

me envie apenas um arquivo zip contendo apenas os arquivos modificados. o arquivo zip deve manter a extrutura do projeto. aviso; a past DOC mudou para docs.

$> tree
.
├── config
├── docs
├── src
└── target
    ├── debug
    │   ├── build
    │   └── incremental
    └── release
        ├── build
        ├── examples
        └── incremental

12 directories
