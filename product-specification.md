# Especificação do produto

## 1. Visão geral

O Linux Crosshair & Cursor Studio será um aplicativo Linux independente para personalização de mira e ponteiro do mouse. O foco inicial é Arch Linux com KDE Plasma, usando overlays externos e sem modificar arquivos dos jogos ou injetar código nos processos.

## 2. Funcionalidades

### Mira

Dois modos principais:

- **Window Center:** mira fixa no centro da tela, com ajustes horizontal, vertical e de posição.
- **Follow Mouse:** mira acompanha o cursor em tempo real, com movimento suave, baixa latência e deslocamento configurável.

O editor deverá permitir cor, transparência, espessura, comprimento, espaçamento central, formato, tamanho, contorno, sombra, ponto central, rotação e escala. Presets poderão ser salvos, editados, duplicados e excluídos.

### Hotkeys

A configuração padrão será M5 para ligar/desligar a mira. O usuário poderá trocar por qualquer tecla, usar botões adicionais do mouse, capturar a tecla pressionada, escolher Toggle ou Hold e definir atalhos independentes para alternar o modo e o ponteiro.

### Ponteiro personalizado

O sistema deverá importar PNG, PNG transparente, SVG e WebP. A biblioteca terá miniaturas, nome, visualização ampliada, aplicar, remover, favoritos, categorias e presets.

Os controles incluirão tamanho, escala, transparência, rotação, hotspot, posição horizontal/vertical, contorno e sombra. O hotspot poderá ser escolhido visualmente clicando na imagem.

Deverão existir configurações para ponteiro normal, clique, carregamento, seleção e ponteiro personalizado para jogos. Se a substituição nativa não for possível, poderá ser usado overlay independente, respeitando as limitações do ambiente.

### Preview e interface

A interface terá tema escuro, design minimalista, elementos arredondados, animações suaves, ícones modernos e layout responsivo. As páginas planejadas são Dashboard, Crosshair Editor, Cursor Studio, Biblioteca de imagens, Presets, Hotkeys, Configurações e Sobre.

O Dashboard exibirá estados da mira e do ponteiro, modo atual, atalhos, último preset e controles de ativação.

### Presets

Presets completos poderão incluir mira, ponteiro, hotkeys, tamanho, cores, transparência e modo de funcionamento, com importação e exportação.

## 3. Requisitos técnicos

- Rust como tecnologia principal do núcleo.
- Renderização vetorial e suporte a PNG transparente.
- Persistência de configurações.
- Múltiplos monitores e posicionamento preciso.
- Baixo consumo e baixa latência.
- Código modular.
- Detecção automática do ambiente gráfico.
- Backends específicos para X11 e Wayland.
- Overlay que permita cliques através dele sem bloquear o jogo.

## 4. Instalação e distribuição

A entrega deverá incluir PKGBUILD, script de instalação, dependências documentadas, atalho de menu, ícone, desinstalador e instruções de compilação para Arch Linux.

## 5. Testes mínimos

Window Center, Follow Mouse, M5, hotkeys personalizados, importação de PNG, transparência, hotspot, troca de ponteiros, múltiplos monitores, KDE Plasma Wayland e KDE Plasma X11.
