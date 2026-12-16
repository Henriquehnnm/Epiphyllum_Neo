# Arquitetura do Epiphyllum Neo

Data: 2026-12-16.

Ação: `N0.A3`.

Este documento define a arquitetura-alvo do Neo. Ele é normativo para as
próximas ações: `N1` em diante deve implementar contratos compatíveis com ele.

## 1. Princípios permanentes

1. **Núcleo sem host.** O núcleo de emulação não conhece janela, GUI, Android
   SDL, Vulkan ou OpenGL.
2. **Apresentação própria.** A camada de apresentação pertence ao Neo e controla
   filas, pacing, captura, overlay e fallback.
3. **Paridade OpenGL/Vulkan.** Nenhuma feature essencial pode existir apenas em
   um dos dois backends.
4. **Frame generation desde o desenho.** Interpor apresentação e frame
   generation no início evita refazer o pipeline.
5. **Frontends desacoplados.** Desktop, mobile e libretro devem compartilhar o
   mesmo núcleo por contratos estáveis.
6. **Observabilidade desde o início.** Frame real e frame interpolado são
   distintos em métricas.
7. **Clean-room.** Frameworks e bibliotecas de terceiros são permitidos se
   tiverem licença auditada.

## 2. Stack escolhido

### 2.1 Janela e eventos

- **`winit`** para criar janelas e traduzir eventos.
- O Neo não usa nenhum framework de aplicação para controlar a apresentação.

### 2.2 Interface de usuário

- **`egui`** para interface imediata.
- **`egui-winit`** para integração de eventos, cursor e clipboard.
- O Neo compõe a malha da UI no próprio fluxo de apresentação.
- **`eframe` não é usado como controlador principal**, porque tende a esconder
  surface, loop e renderer.

### 2.3 Backend OpenGL

- **`glutin`** para contexto e surface OpenGL/GLES.
- **`glow`** para funções OpenGL/WebGL.
- A criação de surface em Android ocorre apenas em `Resumed` e é destruída em
  `Suspended`.

### 2.4 Backend Vulkan

- **`ash`** para Vulkan.
- O Neo precisa de controle direto de `VkSwapchainKHR`, filas, semáforos,
  fences e ponteiros de substituição exigidos pelo AMD FSR.
- **`wgpu` não é adotado** para a apresentação principal, porque abstrai demais
  o swapchain e a topologia de filas.

### 2.5 Áudio

- **`cpal`** como camada de Áudio do host.
- O Neo mantém controle do mixer, formato, callback e medição de latência.

### 2.6 CLI e ferramentas

- Futuramente, CLI e harness usarão contratos declarativos; a escolha exata de
  biblioteca de CLI entra na `N1.A3`.

## 3. Estratégia de plataformas

Decisão do desenvolvedor: **interface desacoplada para mobile futuro e
libretro**.

Isso significa:

- a vertical slice inicial continua sendo validável em desktop;
- os frontends são adaptadores finos sobre contratos de núcleo;
- Android e libretro não podem fazer o núcleo conhecer detalhes de plataforma;
- a UI e o pipeline de apresentação aceitam múltiplos destinos;
- Android usa `winit` para janela, `glutin`/`glow` ou `ash` conforme o
  renderer, e `cpal` para áudio;
- libretro exigirá um adaptador de vídeo, áudio e entrada, mantendo o mesmo
  núcleo.

## 4. Diagrama de camadas

```text
frontends
  desktop GUI | CLI | Android | libretro
      |
      v
host facade
  janela, eventos, áudio, relógio, captura, configuração persistente
      |
      v
núcleo Neo
  scheduler, CPU, mapa de memória, loader, HLE, GPU PICA200, DSP
      |
      v
renderers
  OpenGL via glutin/glow | Vulkan via ash
      |
      v
apresentação
  composição, captura, pacing, interposer, frame generation, overlay
```

## 5. Contratos arquiteturais

### 5.1 Fronteira núcleo/host

O núcleo recebe:

- título carregado e caminhos de dados;
- frame de entrada determinístico;
- configuração validada;
- relógio e agendador;
- callbacks de vídeo e áudio.

O núcleo não recebe:

- `Window`, `WindowId`, eventos brutos de GUI;
- instâncias de Vulkan/OpenGL;
- objetos específicos de Android, SDL ou libretro.

### 5.2 Contrato de renderer

Cada renderer precisa implementar um conjunto comum de operações:

- receber framebuffers guest por tela/olho;
- produzir surfaces de tela ou olho;
- aplicar filtros de adaptação;
- compor layout;
- capturar a mesma composição filtrada;
- entregar o quadro composto à apresentação;
- reportar capacidades, limites e fallback.

### 5.3 Contrato de apresentação

A apresentação precisa ser dona de:

- fila de jogo;
- fila de compute assíncrono;
- fila de apresentação;
- fila de aquisição de imagem;
- pacing;
- overlay/UI;
- contagem de imagens e frames em voo;
- métricas de frame real e interpolado.

### 5.4 Contrato de telemetria

Todo frame precisa carregar:

- sequência;
- tipo real ou interpolado;
- tempo de trabalho excluindo frame limiter e vsync;
- tempo de apresentação e latência;
- backend e resolução;
- título e build.

### 5.5 Contrato de áudio

O áudio do host precisa:

- expor callback de baixa latência;
- permitir formato negociado;
- medir sub/overruns;
- manter bufferização fora do caminho quente;
- separar DSP do 3DS do transporte do host.

## 6. Mapa de crates alvo

Nenhum crate vazio deve ser criado antecipadamente. O mapa abaixo é alvo;
cada crate entra quando a ação correspondente for executada.

### 6.1 Núcleo e utilitários

| Crate alvo | Responsabilidade | Pode depender de |
|---|---|---|
| `neo-core` | tipos, erros, traits e invariantes básicas | nada de emulação ou host |
| `neo-config` | configuração global, por jogo, migração e defaults | `neo-core` |
| `neo-input` | entrada determinística e mapeamento de dispositivos | `neo-core` |
| `neo-telemetry` | logs, eventos, métricas e esquema de amostras | `neo-core` |
| `neo-loader` | NCCH/CCI/ELF, title IDs e regiões | `neo-core` |
| `neo-memory` | mapa de memória guest, MMU/MPU e barramentos | `neo-core` |
| `neo-cpu-arm11` | ARM/Thumb, exceções, CP15 e periféricos essenciais | `neo-core`, `neo-memory` |
| `neo-gpu` | processamento de command lists PICA200 e contratos de renderer | `neo-core` |
| `neo-dsp` | DSP, áudio guest e mixer | `neo-core` |
| `neo-hle` | serviços, loader de sistema e filesystem virtual | `neo-core`, `neo-memory`, `neo-loader` |
| `neo-system` | scheduler, ciclo de sistema e API pública do emulador | núcleo listado acima |

### 6.2 Host, renderers e apresentação

| Crate alvo | Responsabilidade | Pode depender de |
|---|---|---|
| `neo-audio-host` | transporte de áudio do host, callback e latência | `neo-dsp`, `neo-core` |
| `neo-fsr-sys` | fronteira FFI do SDK AMD FSR, `unsafe` isolado | nada do núcleo |
| `neo-frame-generation` | política de frame generation, câmera, jitter e estado | `neo-core`, `neo-gpu` |
| `neo-present` | composição, captura, filas, pacing e interposer | `neo-core`, `neo-gpu`, `neo-telemetry` |
| `neo-renderer-gl` | backend OpenGL/GLES | `neo-gpu`, `neo-core`, `glutin`, `glow` |
| `neo-renderer-vk` | backend Vulkan | `neo-gpu`, `neo-core`, `ash` |
| `neo-frontend-facade` | fachada de host compartilhada por frontends | `neo-system`, `neo-present`, `neo-audio-host`, `neo-config`, `neo-input`, `neo-telemetry` |
| `neo-frontend-desktop` | frontend desktop com `winit` e `egui` | `neo-frontend-facade`, renderers e apresentação |
| `neo-frontend-android` | futuro adaptador Android | `neo-frontend-facade` e renderadores |
| `neo-frontend-libretro` | futuro adaptador libretro | `neo-frontend-facade` |
| `neo-cli` | CLI, smoke tests e utilidades | `neo-frontend-facade`, `neo-telemetry`, ferramentas de teste |
| `neo-difftest` | execução do harness diferencial e comparação | `neo-frontend-facade`, `neo-telemetry` |

### 6.3 Regras de dependência

1. `neo-core` não depende de host, GUI, GPU API, áudio host ou emulação.
2. O núcleo pode depender de utilitários puros, mas nunca de `winit`, `egui`,
   `glutin`, `glow`, `ash`, `cpal`, Android ou libretro.
3. `neo-renderer-gl` e `neo-renderer-vk` implementam contratos definidos em
   `neo-gpu`; não podem ser dependências do núcleo.
4. `neo-present` depende de abstrações de apresentação e telemetria; backends
   concretos entram por traits, não por acoplamento direto ao núcleo.
5. `neo-fsr-sys` é o único crate com FFI de SDK de terceiros e concentra
   `unsafe`.
6. Frontends dependem da fachada, nunca o contrário.
7. `neo-difftest` executa o Neo e o Legacy como processos separados; não há
   dependência de código C++.
8. Nenhuma dependência gráfica ou de UI entra em `neo-system` ou nos crates de
   emulação.
9. Novos crates só podem ser criados quando uma ação precisar deles.

## 7. Alternativas rejeitadas

| Alternativa | Motivo |
|---|---|
| `eframe` como controlador principal | Esconde surface, loop e renderer; dificulta interposer |
| `wgpu` como caminho principal | Abstrai swapchain e filas; risco para substituição exigida pelo FSR |
| Vulkan sem OpenGL | Viola a paridade permanente |
| OpenGL sem Vulkan | Viola a paridade permanente |
| Áudio nativo em cada plataforma | Custo inicial excessivo sem ganho de arquitetura |
| GUI acoplada ao núcleo | Impede desktop, Android e libretro compartilharem o mesmo núcleo |

## 8. Riscos registrados

- **Interoperabilidade OpenGL/Vulkan:** a frame generation depende do caminho
  Vulkan; a arquitetura precisa separar renderer de apresentação e testar a
  viabilidade da composição na `N1.A4` e `N4.A5`.
- **Android:** a separação de frontends reduz retrabalho, mas o custo de ciclo
  de vida e empacotamento continua sendo fase futura.
- **libretro:** o adaptador não pode comprometer os contratos de apresentação
  exigidos pelo primeiro alpha.

## 9. Fontes

- [`architecture_research.md`](architecture_research.md)
- [`licenses.md`](licenses.md)
- [`fsr3_frame_generation.md`](fsr3_frame_generation.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
</content>