# Linux Crosshair & Cursor Studio

Aplicativo Linux em Rust para personalização de mira e ponteiro do mouse, com foco inicial em Arch Linux + KDE Plasma.

> **Status:** MVP funcional compilado. A interface, o editor de mira, o preview, a persistência e a importação de ponteiro já estão implementados. O overlay externo, hotkeys globais e integração completa com cada compositor continuam em desenvolvimento.

## O que já funciona

- Interface gráfica em Rust com egui.
- Modo Window Center no preview.
- Modo Follow Mouse no preview.
- Ativar/desativar a mira.
- Cor, espessura, comprimento, espaçamento, transparência, ponto central e contorno.
- Importação de PNG, SVG, WebP, JPG e JPEG.
- Escala do ponteiro.
- Salvamento da configuração em diretório padrão do sistema.
- Criação de presets durante a sessão.
- Detecção de X11/Wayland e ambiente desktop.
- Matriz de capacidades e avisos de limitação do compositor.

## Compilar e executar

```bash
cargo run --release
```

O binário compilado fica em `target/release/linux-crosshair-cursor-studio`.

## Limitações atuais

O MVP ainda não captura o cursor global fora da janela, não registra M5 globalmente e não cria um overlay click-through definitivo sobre outros processos. Essas funções dependem de backends específicos para X11 e Wayland. Em Wayland, captura global, ocultação nativa do cursor e overlays são limitados pelo compositor e pelas permissões disponíveis.

O aplicativo informa o ambiente detectado para evitar prometer recursos incompatíveis. O próximo backend prioritário é KDE Plasma X11, seguido por uma integração Wayland baseada nas APIs permitidas pelo compositor.

## Arquitetura

- `src/main.rs`: interface, estado, editor, preview e persistência.
- `src/platform.rs`: detecção de sessão e capacidades X11/Wayland.
- `Cargo.toml`: dependências e perfil de release.

## Prioridades seguintes

1. Overlay externo real com click-through.
2. Follow Mouse global no backend X11.
3. Hotkey M5 e botões adicionais.
4. Biblioteca visual de ponteiros com preview real e hotspot.
5. Presets persistentes e importação/exportação.
6. PKGBUILD e testes em KDE Plasma Wayland/X11.

## Segurança e limites

O projeto não modifica arquivos de jogos, não injeta código em processos e não interfere no tráfego de rede. A implementação deve informar claramente quando uma capacidade não estiver disponível no ambiente gráfico.

## Referência

A ideia foi inspirada pelo projeto [`mmlo/gnome-sober-crosshair`](https://github.com/mmlo/gnome-sober-crosshair). Nenhum código foi copiado nesta etapa; a implementação é independente e deverá respeitar a licença do projeto de referência.
