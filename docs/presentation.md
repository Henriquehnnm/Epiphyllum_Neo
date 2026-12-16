# Apresentação, interposer e frame generation

Data: 2026-12-16.

Ação: `N0.A3`.

Este documento define o pipeline de apresentação do Neo, as filas explícitas, o
contrato de substituição de swapchain e o comportamento da frame generation. Ele
é vinculativo para `N1.A4`, `N4.A4` e `N4.A5`.

## 1. Pipeline canônico

A ordem é a mesma do contrato de produto do Legacy:

```text
framebuffers guest por tela/olho
  -> surfaces de tela/olho
  -> adaptação de janela por tela/olho
  -> composição no layout
  -> captura/dumping, quando solicitado
  -> quadro real composto
  -> apresentação FSR ou apresentação normal
```

Invariantes:

1. A adaptação é aplicada uma única vez por tela/olho.
2. O transporte final não é uma etapa de filtragem.
3. Captura e video dumping usam a mesma composição filtrada.
4. Frame interpolado nunca é contado como frame real.
5. Sem suporte, a apresentação normal é usada com aviso claro.

## 2. Estruturas alvo

### 2.1 Quadro composto

O quadro composto precisa carregar:

- `sequence`: número do frame guest;
- `kind`: real ou interpolado;
- `eye_surfaces`: uma entrada por tela/olho;
- `layout`: dimensões, posições, modo estéreo e opacidades;
- `camera`: posição, up, right, forward e jitter resetável;
- `present_time`: alvo de apresentação;
- `backend_handle`: identificador opaco do destino;
- `capabilities`: recursos disponíveis na GPU/API atual.

### 2.2 Fronteira de apresentação

`neo-present` recebe quadros compostos e decide:

- apresentar normalmente;
- apresentar pelo swapchain de substituição;
- degradar com aviso explícito;
- medir apresentação, pacing e latência.

A GUI e a captura não acessam diretamente o swapchain.

## 3. Filas explícitas

A arquitetura precisa manter quatro filas:

1. **Fila de jogo:** renderização, composição e preparação do FSR.
2. **Fila de compute assíncrono:** opcional para workloads auxiliares.
3. **Fila de apresentação:** usada pelo swapchain de substituição; não deve ser
   usada pelo renderer do Neo.
4. **Fila de aquisição de imagem:** dedicada, de preferência não usada pelo
   renderer.

Regras:

- A fila de apresentação é separada da fila de jogo.
- A fila de aquisição é separada para não atrasar sinalização de semáforo.
- Compute assíncrono é opcional; se o caminho de interpolação usar essa fila,
  ela precisa ser testada e registrada.
- Submissões por fila aceitam callback, permitindo ordenar trabalho sem
  `waitIdle`.

## 4. Integração Vulkan / AMD FSR

### 4.1 Papel do `ash`

O Neo usa `ash` porque precisa de:

- criar e destruir `VkSwapchainKHR`;
- criar filas e famílias de filas;
- criar semáforos, fences e command buffers;
- consultar e instalar ponteiros de substituição;
- medir contagem real de presents.

### 4.2 Papel do `neo-fsr-sys`

`neo-fsr-sys` é a única fronteira FFI do SDK. Ela encapsula:

- criação e destruição de contexto FFX;
- configuração;
- consulta de funções de substituição;
- callback de gravação da interpolação;
- inspeção de suporte e capacidade.

Nenhum outro crate pode usar diretamente o FFI do SDK.

### 4.3 Sequência de integração alvo

```text
1. Criar instância, device e filas em `ash`.
2. Criar surface e swapchain Vulkan inicial.
3. Criar contexto FFX de frame generation por swapchain.
4. Consultar ponteiros de substituição.
5. Substituir as operações de swapchain pelo caminho FFX.
6. Compor o quadro real em surface/textura própria.
7. Fornecer dados de câmera e jitter para PrepareV2.
8. Gravar e despachar a interpolação.
9. Compor UI/overlay na fila explícita.
10. Apresentar pelo ponteiro de present substituído.
```

O `ffxConfigure` → `PrepareV2` → dispatch precisa respeitar a ordem exigida
pela API.

### 4.4 Callback de interpolação

O Neo fornece um callback que grava a interpolação no command buffer adequado.
O destino da interpolação é da camada de apresentação, não do renderer guest.

Se a gravação falhar:

- não apresentar conteúdo não inicializado;
- degradar para apresentação normal;
- registrar erro e avisar o usuário.

### 4.5 Pacing

- vsync desligado;
- pacing controlado pela camada de apresentação;
- quando o driver oferecer pacing assistido, ele pode ser usado;
- métricas separam frame real, interpolado e tempo de espera de frame limiter.

## 5. Caminho OpenGL

O backend OpenGL continua sendo cidadão de primeira classe. O pipeline precisa
manter a mesma ordem canônica.

Desenho alvo:

1. `glutin/glow` renderiza e compõe o quadro real.
2. A composição produz um framebuffer offscreen por layout.
3. A apresentação tenta apresentar por meio da camada Vulkan quando houver
   interoperabilidade suportada.
4. Sem interoperabilidade suportada, a apresentação OpenGL normal é usada.
5. A frame generation fica desativada nesse caso, com aviso claro e registro em
   telemetria.

 Interoperabilidade é tratada como requisito de pesquisa da `N1.A4`:

- caminho com memória externa/semáforos;
- custo de cópia registrado;
- limitações de GPU e driver documentadas;
- fallback determinístico.

### Regra de paridade

Enquanto o caminho OpenGL completo de frame generation não estiver validado,
a documentação e a UI não podem declarar paridade total. A paridade é
alvo permanente, não uma suposição atual.

## 6. UI e overlay

- `egui` produz a malha de UI.
- A composição de UI ocorre na fila explícita de apresentação ou de jogo,
  conforme o modo do swapchain de substituição.
- A UI não é desenhada dentro do renderer guest.
- A UI precisa permitir mostrar:
  - suporte à frame generation;
  - latência;
  - estado real/interpolado;
  - fallback ativo.

## 7. Captura, screenshot e video dumping

- A captura ocorre antes da apresentação FSR.
- Ela reutiliza o quadro composto e os filtros.
- Capturas não contam como apresentação.
- Video dumping precisa manter layout, dimensões e shader iguais à apresentação.
- Nenhum dump entra no repositório.

## 8. Camera, motion vectors e limitações

- Camera data é explícita e resetável.
- O 3DS não produz motion vectors.
- A linha FSR pode usar optical flow; a qualidade inferior é limitação
  conhecida.
- As duas viewports/olhos e o 3D slider exigem decisão própria de dados de
  câmera.
- Qualquer limitação precisa aparecer na UI, telemetria e ledger.

## 9. Métricas e observabilidade

Cada apresentação registra:

- `guest_sequence`;
- `real_present_count`;
- `interpolated_present_count`;
- `frame_generation_enabled`;
- `present_backend`;
- `present_time_ms`;
- `pacing_wait_ms`;
- `latency_ms`;
- `fallback_reason`.

Regras:

- FPS médio e percentis usam frames reais.
- Latência média e p95/p99 incluem o custo da frame generation quando ativa.
- Nenhuma métrica de desempenho conta frame interpolado como execução do
  emulador.

## 10. Fallbacks obrigatórios

| Condição | Comportamento |
|---|---|
| GPU/API sem suporte | frame generation desligada, apresentação normal, aviso claro |
| Loader/FFX ausente | fallback normal, erro registrado |
| Falta de filas exigidas | não criar caminho de frame generation |
| Interoperabilidade OpenGL indisponível | apresentação OpenGL normal, FG desligada e aviso |
| Erro na gravação da interpolação | não apresentar lixo; degradar com aviso |
| Medição indisponível | métricas marcadas como desconhecidas, nunca inventadas |

## 11. Riscos e pesquisa obrigatória

- **Interoperabilidade OpenGL/Vulkan:** viabilidade e custo devem ser medidos
  antes de prometer paridade.
- **Linux/Android:** o caminho exige fontes MIT compilados e camada própria,
  usando a API AMD como especificação.
- **Determinismo:** testes diferenciais precisam poder desligar pacing e
  frame generation.
- **Lifecycle Android:** surface é criada em `Resumed` e destruída em
  `Suspended`.

## 12. Fontes

- [`architecture.md`](architecture.md)
- [`fsr3_frame_generation.md`](fsr3_frame_generation.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
- [AMD FSR — Frame Generation Swapchain](https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/)
- [AMD FSR — funções de substituição Vulkan](https://gpuopen.com/manuals/fsr_sdk/reference_documentation/structs/ffx_swapchain_replacement_functions/)
</content>