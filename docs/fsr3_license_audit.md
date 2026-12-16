# Auditoria de licença e redistribuição — AMD FSR SDK

Data: 2026-12-16.

Ação: `N0.A2` — escolher a licença do Neo.

Esta auditoria é documental e de engenharia de distribuição. Ela registra
termos públicos, obrigações técnicas de integração e consequências para o Neo.
Ela não substitui parecer jurídico nem copia código-fonte de terceiros.

## 1. Escopo

A auditoria cobre os artefatos do **AMD FSR SDK 2.4** relevantes para o Neo:

- efeitos de upscaling de `AMD FSR™ Upscaling 4.1.2` e
  `AMD FidelityFX™ Super Resolution 3.1.6`;
- efeitos de frame generation de `AMD FSR™ Frame Generation 4.0.2`,
  `AMD FSR™ Frame Generation (Swapchain) 4.0.0`,
  `AMD FidelityFX™ Super Resolution Frame Generation 3.1.6` e
  `AMD FidelityFX™ Super Resolution Frame Generation (Swapchain) 3.1.7`;
- loader e DLLs `amd_fidelityfx_loader_vk.dll`,
  `amd_fidelityfx_upscaler_vk.dll` e
  `amd_fidelityfx_framegeneration_vk.dll`.

## 2. Estado público da linha FSR em 2026

A linha "FSR 3" continua sendo uma família dentro do **AMD FSR SDK 2.4**
("Redstone"). Os componentes relevantes para o Neo são:

| Componente | Versão | Observação |
|---|---:|---|
| AMD FSR Upscaling | 4.1.2 | ML; fallback automático para a linha 3.1.6 em hardware sem suporte |
| AMD FSR Frame Generation | 4.0.2 | ML; Vulkan em paridade com DX12 no SDK 2.4 |
| AMD FSR Frame Generation (Swapchain) | 4.0.0 | substituição de `VkSwapchainKHR` |
| FidelityFX Frame Generation (Swapchain) | 3.1.7 | caminho analítico de fallback |
| FidelityFX Frame Generation | 3.1.6 | caminho analítico de fallback |

A documentação confirma que o SDK 2.4 traz **Vulkan em paridade de features com
DirectX 12** para upscaling e frame generation, com integração pelos binários
do SDK. Em outras GPUs, a API seleciona a linha analítica 3.1.6/3.1.7.

## 3. Termos de licença

A página oficial de licença do AMD FSR SDK apresenta dois blocos distintos:

1. Um termo de redistribuição em **forma binária**, com obrigação de manter
   avisos e sem engenharia reversa.
2. Um termo **MIT** para os arquivos fonte indicados no SDK.

Consequência prática: a licença não pode ser tratada como se todo o pacote
tivesse um único termo. Os arquivos fonte, os headers, os binários assinados e
os binários gerados pelo Neo precisam permanecer separados no inventário de
proveniência.

Para o Neo:

- fontes MIT podem ser estudados, compilados e atribuídos;
- DLLs assinadas da AMD não devem ser relicenciadas como código do Neo;
- redistribuição de DLLs assinadas exige manter o termo AMD aplicável;
- engenharia reversa de binários assinados não é permitida.

## 4. Obrigação técnica de integração

A documentação do SDK informa que a integração oficial em SDK 2.4 usa o
`ffxCreateContext` por meio de um **loader assinado** e que as aplicações devem
usar as DLLs assinadas publicadas pela AMD. Em Vulkan, o loader é
`amd_fidelityfx_loader_vk.dll`; os efeitos são fornecidos em
`amd_fidelityfx_upscaler_vk.dll` e `amd_fidelityfx_framegeneration_vk.dll`.

Isso é uma obrigação de integração oficial, não apenas um direito de licença.

Consequência para o Neo:

- Windows tem um caminho oficial claro: usar o loader assinado e publicar os
  binários separadamente, com os termos AMD aplicáveis.
- Linux e Android não têm suporte oficial equivalente nesta linha; a rota de
  compilar fontes MIT e escrever a própria camada de apresentação continua sendo
  a hipótese de trabalho do Neo.
- A hipótese deixa de ser uma integração "oficial AMD" e passa a ser uma
  implementação própria inspirada na API pública, com atribuição preservada.

Essa diferença precisa ficar explícita na arquitetura e no ledger de
proveniência: usar a API como especificação é distinto de incorporar o SDK
oficial.

## 5. Frame generation e swapchain

A documentação do SDK 2.4 confirma que, em Vulkan, o swapchain de frame
generation substitui o `VkSwapchainKHR` e devolve ponteiros de substituição
para operações de criação, aquisição e apresentação.

Isso mantém as decisões permanentes do Neo em `AGENTS.md` §7:

- quatro filas explícitas;
- pacing próprio;
- composição de UI em fila explícita;
- frame interpolado nunca contado como frame real;
- fallback claro quando o caminho não for suportado.

A auditoria também confirma a relevância de camera data e ordem de chamada do
`ffxConfigure` → `PrepareV2` → dispatch, já registrada em
[`fsr3_frame_generation.md`](fsr3_frame_generation.md).

## 6. Consequências para a licença do Neo

A licença escolhida para o Neo é **`MIT OR Apache-2.0`**.

Ela é compatível com os termos MIT dos fontes do SDK, desde que:

- o Neo não inclua binários assinados AMD em `LICENSE-MIT` ou
  `LICENSE-APACHE`;
- cada dependência mantenha sua licença própria;
- haja inventário de terceiros com versão, procedência, termos e arquivos;
- redistribuição do Neo documente a presença e a ausência de efeitos AMD.

Binários assinados, quando usados, serão tratados como artefatos de terceiros
não cobertos pela licença do Neo.

## 7. Riscos e limitações

- **Suporte Linux/Android:** a documentação oficial consultada mantém a
  exigência do loader e das DLLs assinadas e não apresenta um suporte completo
  equivalente para Linux/Android. O caminho MIT compilado continua sendo uma
  hipótese técnica, não uma promessa de suporte AMD.
- **Automatic version selection:** a documentação descreve seleção automática de
  implementações e atualização por driver em alguns cenários; o Neo deve
  permitir fixar ou desativar efeitos quando isso afetar reprodutibilidade.
- **Sem engenharia reversa:** o Neo não pode derivar comportamento destes
  binários por engenharia reversa.
- **Divergência pública:** permanece a divergência pública de leitura sobre
  alguns binários assinados; o tratamento conservador deste projeto é separá-los
  da licença do Neo.

## 8. Fontes

- [AMD FSR SDK — página do SDK](https://gpuopen.com/amd-fsr-sdk/)
- [AMD FSR SDK 2.4 — anúncio "Redstone"](https://gpuopen.com/learn/amd-fsr-sdk-2-4-rx-6000-ryzen-apus/)
- [AMD FSR SDK — introdução](https://gpuopen.com/manuals/fsr_sdk/getting-started/)
- [AMD FSR API — introdução](https://gpuopen.com/manuals/fsr_sdk/getting-started/ffx-api/)
- [AMD FSR SDK — licença](https://gpuopen.com/manuals/fsr_sdk/license/)
- [Pesquisa anterior de frame generation](fsr3_frame_generation.md)
</content>