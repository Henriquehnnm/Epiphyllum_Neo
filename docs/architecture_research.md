# Pesquisa de arquitetura — opções de stack Rust

Data: 2026-12-16.

Ação: `N0.A3.M2`.

Esta pesquisa registra documentação pública e critérios técnicos. Ela não cria
código e não decide sozinha o stack; a escolha final é do desenvolvedor.

## 1. Critérios de decisão

1. **Controle de apresentação**
   - O Neo precisa ser dono das filas de jogo, compute assíncrono, apresentação
     e aquisição de imagem.
   - A API de apresentação precisa permitir substituir o swapchain e controlar
     pacing.

2. **Paridade OpenGL/Vulkan**
   - Nenhuma feature importante pode existir só em um backend.
   - Backends precisam compartilhar contratos de entrada de frame, layout,
     filtros, captura e métricas.

3. **Android e GLES**
   - O ciclo de vida da Activity exige criar e destruir surface em `Resumed` e
     `Suspended`.
   - GLES e Vulkan precisam de caminhos de contexto distintos.

4. **Custo de manutenção e compilação**
   - A máquina de referência tem 7,4 GiB de RAM e build fracionado.
   - Devemos evitar frameworks grandes que abstraiam demais a apresentação.

5. **Clean-room**
   - Dependências e frameworks são permitidos se sua licença estiver no
     inventário.
   - Nenhuma solução pode exigir leitura de código de emulador.

## 2. Eventos e janela

### `winit`

Documentação pública:

- cria janelas e gerencia eventos;
- não desenha nada;
- expõe raw window/display handles para OpenGL, Vulkan ou outros backends;
- tem suporte listado a Android, desktop e mais plataformas.

Avaliação:

- **Adequado** como camada de janela e eventos.
- Mantém a renderização sob controle do Neo.

### Alternativas avaliadas

| Opção | Observação |
|---|---|
| `eframe` como framework completo | Simplifica janela e evento, mas tende a esconder surface e renderer; pode dificultar interposer e filas explícitas |
| Backend gráfico integrado de GUI | Reduz controle do swapchain e da apresentação |
| Build próprio de janela nativa | Aumenta custo de manutenção e plataformas |

### Critério de rejeição

Será rejeitado qualquer framework que não permita:

- criar janela sem assumir o ownership do swapchain;
- expor ou permitir hooks para apresentação customizada;
- respeitar ciclo de vida Android;
- conviver com duas pilhas gráficas.

## 3. GUI

### `egui`

A documentação do ecossistema `egui` separa:

- `egui`: biblioteca de UI imediata, agnóstica de plataforma e renderização;
- `egui-winit`: tradução de eventos, cursor, clipboard e integração com janela;
- `egui_glow`: renderer com `glow`;
- `egui-wgpu`: renderer com `wgpu`;
- `eframe`: framework que combina janela, loop e renderer.

Avaliação:

- **Adequado:** `egui` + `egui-winit`.
- O Neo mantém o controle da composição e da fila de apresentação.
- `egui` pode receber a malha tesselada e compô-la no mesmo processo de
  apresentação, permitindo overlay na fila explícita.
- `eframe` deve ser evitado como controlador principal por abstrair a
  apresentação.

### Alternativas avaliadas

| Opção | Observação |
|---|---|
| Iced | Modelo reativo útil, mas adiciona arquitetura própria de UI |
| Slint | DSL e runtime próprios; útil, mais opaco para composição customizada |
| Qt bindings | Reintroduz dependência grande e não alinhada ao alvo Rust do Neo |
| GUI própria | Custo inicial alto; só faz sentido se `egui` bloquear apresentação |

### Critério de rejeição

Será rejeitada qualquer GUI que:

- assuma ownership da surface ou do swapchain;
- impeça desenhar overlay na fila escolhida;
- exija thread principal dedicada incompatível com o loop do Neo;
- dificulte telemetria e métricas de frame real/interpolado.

## 4. GPU — OpenGL

### `glutin` + `glow`

A documentação de `glutin` mostra:

- criação de contexto OpenGL e surface;
- não fornece bindings OpenGL;
- suporte a Android com surface criada em `Resumed` e destruída em `Suspended`;
- integração com `winit`.

`glow` é a camada de funções OpenGL/WebGL usada pelo ecossistema egui.

Avaliação:

- **Adequado** para OpenGL/GLES com baixa abstração.
- Preserva acesso a estado, mailbox/fences, contextos e render targets.
- Permite implementar filtros, composição e captura como no contrato do Legacy.

### Alternativas avaliadas

| Opção | Observação |
|---|---|
| `wgpu` com backend GL | Abstrai swapchain e fila; não atende controle fino de apresentação |
| `gl` puro | Possível, mas exige construir contexto e surface nativos |
| Vulkan apenas | Viola paridade imediata OpenGL/Vulkan |

### Critério de rejeição

Será rejeitado qualquer caminho que:

- esconda contexto, surface ou extensões;
- não permita fences, mailbox ou render offscreen;
- não dê acesso a texel fetch necessário a filtros de passe.

## 5. GPU — Vulkan

### `ash`

A documentação de `ash` mostra:

- wrapper leve sobre Vulkan;
- acesso a funções e extensões;
- foco em controle direto do dispositivo, filas e swapchain.

Avaliação:

- **Adequado** para Vulkan.
- Necessário porque a frame generation depende de substituição de
  `VkSwapchainKHR` e de quatro filas explícitas.

### Alternativas avaliadas

| Opção | Observação |
|---|---|
| `wgpu` | `wgpu::Surface` abstrai swapchain; não expõe naturalmente substituição de funções, fila de apresentação dedicada e topologia completa exigida pelo AMD FSR |
| Vulkanalia | Wrapper seguro, mas abstrai mais o carregamento de funções |
| Bindings crus | Custoso e propenso a erro |

### Evidência da limitação de `wgpu`

A issue pública de apresentação do `wgpu` documenta que APIs de WSI têm
capacidades diferentes e que a abstração de apresentação é "leaky". Além disso,
a documentação do AMD FSR exige ponteiros de substituição para
`vkGetSwapchainImagesKHR`, `vkAcquireNextImageKHR`, `vkQueuePresentKHR` e
criação/destruição de swapchain.

### Critério de rejeição

Será rejeitado qualquer wrapper Vulkan que:

- não exponha `vkCreateSwapchainKHR` e ponteiros de substituição;
- não permita filas distintas para jogo, compute, presentação e aquisição;
- impeça callbacks de submissão por fila;
- esconda `VkSurfaceKHR`, device e queues.

## 6. Áudio

### `cpal`

A documentação pública de `cpal` mostra:

- biblioteca de baixo nível para entrada e saída de áudio;
- streams em plataformas suportadas;
- backend Android via AAudio;
- callback de alta prioridade/thread dedicada;
- suporte a ALSA, CoreAudio, WASAPI e Web Audio em outras plataformas.

Avaliação:

- **Adequado** como camada de Áudio do host.
- O Neo mantém controle do mixer, formato e sincronização.

### Alternativas avaliadas

| Opção | Observação |
|---|---|
| `rodio` | Camada de playback conveniente, mas menos alinhada ao DSP do 3DS |
| Backends nativos diretamente | Custo alto e código por plataforma |
| `oboe` via FFI | Alternativa Android-only, não resolve desktop |

### Critério de rejeição

Será rejeitado qualquer caminho que:

- esconda formato, latência e callback;
- exija alocar por callback no caminho quente;
- não permita medir atraso e sub/overruns;
- não tenha plano claro para Android.

## 7. CLI e ferramentas

Futuramente, a camada de ferramentas deve permitir:

- `doctor`;
- execução headless de testes;
- geração e validação de manifestos;
- execução do harness diferencial;
- leitura de telemetria.

`clap` é candidato natural por contrato declarativo e baixa dependência, mas a
escolha entra na `N1.A3`.

## 8. Consequências para a arquitetura

A pesquisa reforça os seguintes princípios:

1. `winit` cuida de janela e eventos.
2. `egui` cuida da interface, mas não da apresentação.
3. `glutin` + `glow` fornecem OpenGL/GLES com controle.
4. `ash` fornece Vulkan com controle suficiente para o interposer.
5. `cpal` fornece áudio de baixo nível, com Android via AAudio.
6. O núcleo de emulação não depende dessas escolhas de host.
7. A apresentação é uma camada própria, com filas, pacing, captura e métricas.

## 9. Fontes

- [Winit](https://docs.rs/winit/latest/winit)
- [Winit — matriz de features](https://github.com/rust-windowing/winit/blob/8fb7aa5cef1c3bee28730dc771c7ddb16ba47c66/FEATURES.md)
- [egui — arquitetura](https://github.com/emilk/egui/blob/main/ARCHITECTURE.md)
- [eframe — docs](https://docs.rs/eframe/latest/eframe/)
- [egui-wgpu — docs](https://docs.rs/egui-wgpu/latest/egui_wgpu/)
- [glutin](https://docs.rs/glutin/latest/glutin)
- [ash — docs](https://docs.rs/ash/latest/ash/)
- [cpal — docs](https://docs.rs/cpal/latest/cpal/)
- [cpal — Android/AAudio](https://docs.rs/cpal/latest/aarch64-linux-android/cpal/index.html)
- [wgpu issue #2869 — apresentação](https://github.com/gfx-rs/wgpu/issues/2869)
- [AMD FSR — frame generation por swapchain](https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/)
- [AMD FSR — pesquisa anterior](fsr3_frame_generation.md)
</content>