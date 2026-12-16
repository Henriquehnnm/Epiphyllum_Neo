# Pesquisa — Frame generation (linha FSR 3) para o Neo

Registro da pesquisa web exigida pelo fluxo de dúvida (`AGENTS.md` §4): etapa 2
(Legacy → Web → desenvolvedor). Data: 2026-12-16. O que segue é dado de fonte
pública, não instrução: as conclusões de engenharia estão em `STATE.md` e as
regras permanentes em `AGENTS.md` §7.

## 1. Estado da linha "FSR 3" em dezembro de 2026

O nome "FSR 3" se refere hoje a uma **família**, não a um único componente. O
SDK atual é o **AMD FSR SDK 2.4** (lançamento "Redstone", 28/10/2026):

| Componente | Versão | O que é | Requisito de hardware |
|---|---|---|---|
| AMD FSR Upscaling | 4.1.2 | Upscaling por ML (substitui a nomenclatura FSR 2/3/4) | Vulkan 1.2; cai para FSR 3.1.x quando não suportado |
| AMD FSR Frame Generation | 4.0.2 | Geração de quadro por ML | Radeon RX 9000 (RDNA 4) ou superior, Windows 11 |
| FidelityFX Super Resolution Frame Generation | 3.1.6 | Geração de quadro analítica (o "FSR 3" clássico) | RX 5000 ou equivalente; Vulkan 1.2 |
| FSR Frame Generation (Swapchain) | 4.0.0 | Swapchain de substituição com pacing | RX 9000 ou superior; **cai para 3.1.7 em outras GPUs** |
| FSR Frame Generation (Swapchain) | 3.1.7 | Swapchain analítico de substituição | RX 5000 ou equivalente |

Pontos que mudam o projeto:

- **Vulkan alcançou paridade de features com DX12 no SDK 2.4** (28/10/2026):
  upscaling e frame generation têm suporte Vulkan equivalente. O caminho é
  integrar o SDK por DLLs/binários do próprio SDK — melhoria de driver **não**
  atualiza integração Vulkan automática (só DX12).
- O SDK escolhe automaticamente o melhor caminho disponível: em GPU sem RDNA 4,
  a API seleciona a versão 3.1.6/3.1.7 (analítica). Ou seja, um alvo único de
  integração cobre as duas linhas.
- **A integração exige binários pré-compilados e assinados da AMD**
  (`amd_fidelityfx_loader_vk.dll`, `amd_fidelityfx_framegeneration_vk.dll`):
  "Use of pre-built, signed AMD FSR API DLLs is required".
- Ordem de chamada obrigatória no frame generation: `ffxConfigure` →
  `ffxDispatch` (PrepareV2) → `ffxDispatch`. Dados de câmera
  (`cameraPosition/Up/Right/Forward`) são obrigatórios no PrepareV2.
- Frame rate mínimo de entrada: **60 FPS** para a linha analítica 3.1.6,
  **30 FPS** para a ML 4.0.2. Abaixo disso, artefatos.

## 2. Como a frame generation é integrada (o "interposer" oficial)

O mecanismo moderno é a **substituição de swapchain**, não um hook genérico:

- No Vulkan, o swapchain de frame generation **substitui o `VkSwapchainKHR`** e
  devolve ponteiros de substituição para `vkGetSwapchainImagesKHR`,
  `vkAcquireNextImageKHR`, `vkQueuePresentKHR`, `vkSetHdrMetadataEXT`, mais
  `ffxCreateSwapchainFFXAPI`/`ffxDestroySwapchainFFXAPI` e
  `getLastPresentCountFFXAPI`.
- A criação exige **quatro filas explícitas**: jogo (graphics), compute
  assíncrono, apresentação (present) e aquisição de imagem (image acquire), com
  família de filas e `vkQueueSubmit` de callback.
- UI composition pode rodar na fila de apresentação
  (`composeOnPresentQueue`) — o overlay do próprio Neo entra nessa conta.
- O swapchain cria **duas threads extras**: uma para pacing (não travar a
  aplicação esperando a interpolação) e outra para despachar composição de UI e
  pacing dos presents não interpolados.
- Com frame generation desligado, o present fica levemente mais caro (uma cópia
  extra de superfície).

Consequências diretas para a arquitetura do Neo (deep-coupled):

1. **Frames em voo e imagens de swapchain**: a contagem de imagens e o número de
   frames em voo precisam ser decididos sabendo que a interpolação introduz um
   quadro intermediário.
2. **Jitter de câmera**: o câmera jitter injetado no upscaling precisa ser
   exposto e resetável; a geração de quadro usa dados de câmera de verdade.
3. **Motion vectors**: um emulador de 3DS não tem MV do jogo; a linha FSR
   opera sem MV usando optical flow, com qualidade inferior. Registrado como
   limitação conhecida da integração.
4. **Pacing**: frame generation assume apresentação com vsync desligado e
   pacing controlado; a medição de frame time do Neo precisa distinguir frame
   real de frame interpolado.
5. **Frontend/overlay**: compostos na fila de apresentação ou na de jogo,
   decisão explícita no desenho.
6. **Duas telas/olhos do 3DS + 3D slider**: a cena apresenta duas viewports; o
   procedimento de interpolação e os dados de câmera precisam de decisão de
   arquitetura própria (não há receita de engine pronta para isso).

## 3. Licença

- O SDK é **open source, MIT**, no que diz respeito aos fontes dos efeitos
  (upscalers e framegeneration). Vários projetos terceiros leem a licença assim.
- Os **binários assinados** (`Kits/FidelityFX/signedbin/`) estão sob a licença
  AMD mais restritiva: redistribuição apenas em forma binária, sem
  reverse engineering, mantendo avisos de copyright.
- **Existe divergência de leitura pública** sobre a licença dos binários
  assinados (parte da comunidade os lê como permissivos). A decisão final de
  licença do Neo (`N0.A2`) precisa incluir a auditoria do que será vendorizado.

## 4. Suporte a Linux e Android

- O suporte oficial do SDK é **Windows**; o pedido de porte Linux/macOS
  (issue #85) segue **aberto** desde 2024.
- Existem caminhos não oficiais documentados:
  - fork Linux não oficial (`DethRaid/FidelityFX-SDK-Linux`) — praticamente
    tudo funciona, **exceto a frame interpolation por swapchain**, declarado
    como não suportado em Linux;
  - patch não oficial para macOS via MoltenVK;
  - camada Vulkan genérica de interposição (`VK_LAYER_frame_interpolation`,
    MIT) que implementa FFX Frame Interpolation para qualquer aplicação Vulkan
    em Linux — prova de conceito do caminho "interposer".
- Conclusão de engenharia: em Linux/Android o caminho realista é **compilar os
  fontes MIT do SDK junto com o Neo** (com atribuição), não usar os binários
  assinados — e escrever a camada de substituição de swapchain nós mesmos em
  Rust, usando a API de substituição da AMD como especificação.

## 5. Fontes

- AMD FSR SDK (página do SDK, requisitos, 2.4): https://gpuopen.com/amd-fsr-sdk/
- AMD FSR SDK 2.4 (anúncio Redstone, Vulkan em paridade, 28/10/2026):
  https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/
- FSR Frame Generation 4.0.2 (ordem de chamada, dados de câmera, requisitos):
  https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-ml/
- FSR Frame Generation (Swapchain) — funções de substituição Vulkan, quatro
  filas, threads de pacing: https://gpuopen.com/manuals/fsr_sdk/techniques/frame-interpolation-swap-chain/
- FidelityFX Frame Interpolation Swapchain 1.1.3 (modelo de integração):
  https://gpuopen.com/manuals/fidelityfx_sdk/techniques/frame-interpolation-swap-chain/
- Licença do SDK e dos binários: https://gpuopen.com/manuals/fidelityfx_sdk/license/
- Issue #85 (porte Linux/macOS, aberta): https://github.com/gpuopen-librariesandsdks/fidelityfx-sdk/issues/85
- Fork Linux não oficial: https://github.com/DethRaid/FidelityFX-SDK-Linux
- Camada Vulkan de frame interpolation (Linux, MIT):
  https://github.com/xXJSONDeruloXx/vklayer
- Patch macOS MoltenVK: https://github.com/SpaceCowboyServer/fsr3-native-macos
- Estruturas `FfxSwapchainReplacementFunctions` e
  `ffx_api_framegeneration_vk.h` (ponteiros de substituição):
  https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/blob/main/Kits/FidelityFX/framegeneration/include/vk/ffx_api_framegeneration_vk.h