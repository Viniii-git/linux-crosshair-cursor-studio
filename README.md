# Linux Crosshair & Cursor Studio

Aplicativo Linux para personalização de mira e ponteiro do mouse, com foco inicial em **Arch Linux + KDE Plasma**, suporte a overlays externos e uma arquitetura preparada para X11 e Wayland.

> **Status:** especificação e planejamento inicial. O código funcional ainda será implementado. Este repositório não promete recursos que dependem de APIs ou limitações específicas do compositor.

## Objetivo

Criar uma alternativa independente, moderna e leve para configurar uma mira (crosshair) e um ponteiro visual personalizado sem modificar arquivos de jogos, injetar código em processos ou interferir no tráfego de rede.

## Prioridades

1. KDE Plasma no Arch Linux.
2. Modo **Follow Mouse** com baixa latência.
3. Ativação e desativação por M5.
4. Configuração de qualquer tecla ou botão adicional.
5. Importação de imagens PNG transparentes.
6. Editor visual de hotspot.
7. Mira e ponteiro funcionando simultaneamente.

## Escopo planejado

- Mira fixa no centro da tela (**Window Center**).
- Mira que acompanha o cursor (**Follow Mouse**).
- Editor visual de cor, transparência, espessura, tamanho, espaçamento, contorno, sombra, ponto central, rotação e escala.
- Hotkeys configuráveis, incluindo botões adicionais do mouse e modos Toggle/Hold.
- Biblioteca de presets para mira, ponteiro, hotkeys e combinações completas.
- Importação de PNG, SVG e WebP, priorizando PNG transparente.
- Editor visual de hotspot e ajustes de escala, rotação, transparência, contorno e sombra.
- Preview unificado em tempo real.
- Interface escura, responsiva e modular.
- Instalador para Arch Linux com PKGBUILD, atalho de aplicativo, ícone e desinstalação.

## Compatibilidade

| Ambiente | Prioridade | Observação |
| --- | ---: | --- |
| Arch Linux + KDE Plasma Wayland | Alta | Implementação principal planejada |
| Arch Linux + KDE Plasma X11 | Alta | Backend específico para X11 |
| GNOME Wayland | Média | Sujeito às APIs e permissões do compositor |
| GNOME X11 | Média | Backend específico para X11 |
| Outros ambientes Linux | Baixa | Suporte quando tecnicamente viável |

Wayland impõe limitações importantes para captura global de entrada, ocultação do cursor e janelas overlay. O aplicativo deverá detectar o ambiente e informar claramente quando uma função não puder ser oferecida, apresentando uma alternativa técnica quando possível.

## Arquitetura proposta

- **Núcleo em Rust:** modelos de configuração, persistência, presets, detecção de ambiente e coordenação dos backends.
- **Renderização vetorial:** mira e efeitos com posicionamento preciso e suporte a múltiplos monitores.
- **Backends de plataforma:** módulos separados para X11 e Wayland, com capacidades declaradas por ambiente.
- **Camada de entrada:** hotkeys e botões adicionais, respeitando as permissões disponíveis.
- **Biblioteca de assets:** importação, miniaturas, favoritos, categorias e metadados de hotspot.
- **Interface gráfica:** dashboard, editores, biblioteca, presets, hotkeys, configurações e sobre.

Detalhes estão em [`docs/technical-architecture.md`](docs/technical-architecture.md), e o escopo completo está em [`docs/product-specification.md`](docs/product-specification.md).

## Repositório de referência

A ideia foi inspirada pelo projeto [`mmlo/gnome-sober-crosshair`](https://github.com/mmlo/gnome-sober-crosshair). A implementação deste repositório deverá ser independente e respeitar integralmente a licença e os direitos do projeto de referência. Nenhum código foi copiado nesta etapa.

## Desenvolvimento

O código de aplicação ainda será iniciado. Quando a implementação começar, os comandos de build, teste e lint serão documentados aqui e no guia técnico.

Objetivos de qualidade:

- Não entregar botões decorativos ou funcionalidades simuladas.
- Testar Window Center, Follow Mouse, M5, hotkeys, importação de PNG, transparência, hotspot e múltiplos monitores.
- Validar KDE Plasma Wayland e KDE Plasma X11 prioritariamente.
- Manter baixo consumo de CPU/RAM e baixa latência.
- Documentar limitações específicas de cada ambiente gráfico.

## Segurança e limites

O projeto não deve:

- alterar arquivos do Roblox, Sober ou outros jogos;
- injetar código em processos de jogos;
- interferir no tráfego de rede;
- ocultar o cursor original quando isso não puder ser feito corretamente;
- prometer compatibilidade que o compositor ou o protocolo não oferece.

## Licença

A licença do aplicativo será definida antes da primeira versão pública do código. Enquanto este repositório estiver em fase de planejamento, consulte o histórico e os documentos para distinguir especificação de implementação.
