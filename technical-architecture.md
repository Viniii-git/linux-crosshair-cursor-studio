# Arquitetura técnica inicial

## Princípios

1. Separar o núcleo de configuração da interface e dos backends do sistema.
2. Expor capacidades por ambiente, em vez de esconder limitações.
3. Evitar dependência de jogos específicos.
4. Fazer cada recurso importante ser testável sem depender da interface gráfica.
5. Preferir degradação clara a uma simulação que pareça funcional, mas não seja.

## Módulos planejados

```text
src/
├── core/             # modelos, estado, presets e regras
├── config/           # persistência e migrações de configuração
├── input/            # hotkeys, botões adicionais e capacidades
├── overlay/          # ciclo de vida, posicionamento e click-through
├── render/           # mira, ponteiro, efeitos e preview
├── cursor/           # assets, biblioteca e hotspot
├── platform/
│   ├── wayland/      # capacidades e integração Wayland
│   └── x11/          # capacidades e integração X11
└── ui/               # telas e componentes da aplicação
```

## Modelo de capacidades

Cada backend deverá informar o que consegue fazer, por exemplo:

- overlay sempre no topo;
- click-through;
- leitura de posição do cursor;
- captura global de hotkeys;
- ocultação do cursor original;
- múltiplos monitores;
- substituição nativa do cursor.

A interface usará esse modelo para desabilitar apenas o que não é suportado e explicar o motivo ao usuário.

## Plano de implementação

1. Criar workspace Rust e modelos de configuração.
2. Implementar persistência e presets.
3. Implementar detecção de sessão gráfica e matriz de capacidades.
4. Criar overlay Window Center.
5. Criar Follow Mouse e posicionamento em múltiplos monitores.
6. Adicionar hotkeys e M5.
7. Criar biblioteca de imagens e editor de hotspot.
8. Integrar mira e ponteiro no preview unificado.
9. Completar interface e acessibilidade.
10. Empacotar, testar e documentar Arch Linux.

## Critérios de aceite

Um recurso só será marcado como concluído depois de funcionar em ambiente real compatível, ter teste ou procedimento de validação documentado e apresentar uma mensagem clara em ambientes não suportados.
