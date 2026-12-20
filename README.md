# Linux Crosshair & Cursor Studio

Aplicativo Linux em Rust para personalização de mira e ponteiro do mouse, com foco inicial em Arch Linux + KDE Plasma.

> **Status:** MVP funcional compilado com overlay transparente fullscreen, sempre no topo e click-through para uso sobre jogos como Roblox/Sober em ambientes compatíveis.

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
- Overlay transparente para desenhar a mira sobre a tela, ativado pelo botão `Overlay Roblox`.
- Botão M5 global para alternar o overlay em sessões X11.

## Compilar e executar

```bash
cargo run --release
```

O binário compilado fica em `target/release/linux-crosshair-cursor-studio`.

## Instalação no Arch Linux

Com `base-devel`, `git` e `rust` instalados, clone o projeto e instale pelo
`PKGBUILD`:

```bash
sudo pacman -S --needed base-devel git rust gtk3 libx11
git clone https://github.com/Viniii-git/linux-crosshair-cursor-studio.git
cd linux-crosshair-cursor-studio
makepkg -si
```

Depois, abra **Linux Crosshair & Cursor Studio** pelo menu de aplicativos ou
execute:

```bash
linux-crosshair-cursor-studio
```

Para usar o botão M5 em uma sessão X11, o padrão é o botão `9`. Se o mouse
estiver usando outra numeração:

```bash
CROSSHAIR_M5_BUTTON=8 linux-crosshair-cursor-studio
```

Para remover o pacote:

```bash
sudo pacman -R linux-crosshair-cursor-studio-git
```

## Limitações atuais

O overlay usa uma janela nativa transparente, sem decoração, sempre no topo e com eventos do mouse atravessando a janela. Isso permite desenhar sobre o Roblox executado pelo Sober sem modificar arquivos do jogo, injetar código ou interferir na rede.

O modo `Window Center` desenha a mira no centro da tela. Em X11, o app registra o botão lateral M5 globalmente e alterna o overlay mesmo quando o Sober está em foco. A numeração padrão é o botão X11 `9`; se o mouse estiver mapeado de outra forma, use `CROSSHAIR_M5_BUTTON=8` (ou outro número) ao iniciar o app. Em Wayland, o compositor não permite essa captura global direta; use uma sessão X11 ou execute o jogo via XWayland quando disponível.

O aplicativo informa o ambiente detectado para evitar prometer recursos incompatíveis. O próximo backend prioritário é KDE Plasma X11, seguido por uma integração Wayland baseada nas APIs permitidas pelo compositor.

## Arquitetura

- `src/main.rs`: interface, estado, editor, preview e persistência.
- `src/platform.rs`: detecção de sessão e capacidades X11/Wayland.
- `Cargo.toml`: dependências e perfil de release.

## Prioridades seguintes

1. Follow Mouse global e acompanhamento da janela Sober no backend X11.
2. Configuração de botões adicionais e hotkeys.
3. Biblioteca visual de ponteiros com preview real e hotspot.
4. Presets persistentes e importação/exportação.
5. Testes em KDE Plasma Wayland/X11.

## Segurança e limites

O projeto não modifica arquivos de jogos, não injeta código em processos e não interfere no tráfego de rede. A implementação deve informar claramente quando uma capacidade não estiver disponível no ambiente gráfico.

## Referência

A ideia foi inspirada pelo projeto [`mmlo/gnome-sober-crosshair`](https://github.com/mmlo/gnome-sober-crosshair). Nenhum código foi copiado nesta etapa; a implementação é independente e deverá respeitar a licença do projeto de referência.
