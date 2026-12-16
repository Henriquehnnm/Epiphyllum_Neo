# STATE.md — Current state (Epiphyllum Neo)

This file records the actual state, decisions, validations and exact resume
point. It does not replace the roadmap in `TODO.md` nor the rules in
`AGENTS.md`.

## 2026-12-16 — Repository language rule

- All repository files must be written in international English.
- Chat output remains in Brazilian Portuguese.
- `N0.A4` is active; the historical Portuguese prose below is being migrated
  in this action and will be fully replaced before its closure.

## Current position

- Phase: N0 — Governance, charter and target architecture
- Action: N0.A4 — Migrate repository documentation to English
- Microaction: N0.A4.M3 — Migrate the state record
- Stop point: `N0.A4.M2` concluded and committed; `N0.A4.M3` in progress.
  Governance documents are in international English; the state record is next.
- Branch: `master`, upstream `origin/master`
  (`https://github.com/Henriquehnnm/Epiphyllum_Neo.git`)
- Remote: configured on 2026-12-16; current history pushed without `--force`.

## Progresso

- Repositório criado em `~/Projetos/Rust/Epiphyllum_Neo`.
- Governança criada no modelo do Epiphyllum C++ (`AGENTS.md`, `TODO.md`,
  `STATE.md`, `.local_todo.md`), adaptada a um projeto greenfield em Rust.
- Proveniência decidida: **clean-room**; teste diferencial por execução do
  binário C++.
- Ação ativa: `N1.A1` — Cargo workspace e build reproduzível.
- Fase `N0` fechada localmente sem push, por ausência de remote.
- Licença fechada: `MIT OR Apache-2.0`; titularidade `N0.A2`.
- Arquivos legais criados: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE` e
  `docs/licenses.md`.
- Arquitetura fechada: `winit`, `egui`/`egui-winit`, `glutin`/`glow`, `ash` e
  `cpal`; frontends desacoplados para mobile e libretro.
- Nenhum commit de código: a fundação Rust começa na `N1`.
- Fechamento da `N0`: validado localmente; push substituído por registro
  enquanto não houver remote.

## Ambiente

- Mesma máquina do projeto C++: Intel Core i5-1135G7 (4C/8T), Intel Iris Xe
  (GT2), 7,4 GiB de RAM, Fedora Linux 45.
- Toolchain Rust disponível: `rustc 1.100.1 (20ddd0171 2026-11-25)` no PATH.
- Builds seguem a regra da máquina: `CARGO_BUILD_JOBS=2`, `nice`, sem trabalho
  pesado em paralelo com outras cargas.
- Repositório C++ do Epiphyllum: `~/Projetos/C++/Epiphyllum` — é o oráculo de
  teste diferencial e o produto que continua em distribuição.

## Decisões registradas

### 2026-12-16 — Criação do Epiphyllum Neo (desenvolvedor)

O desenvolvedor autorizou a criação do Neo: rewrite moderno em Rust do
emulador, mantido em paralelo — o Epiphyllum em C++ **não** é abandonado e
segue como produto de distribuição nos próximos 5 anos. O Neo roda no próprio
ritmo, "devagar e sempre", até que um dia funcione o suficiente para
substituir a codebase atual.

Consequências registradas:

- O Neo não bloqueia nenhuma fase do C++ (F6/F7 e seguintes).
- Ganho estratégico principal: liberdade de evolução e proveniência própria,
  sem o lastro de compatibilidade obrigatória com o Azahar/Citra.
- O desenvolvimento do Neo acontece em sessão própria; o repositório C++
  registra a decisão em seu `STATE.md`.

### 2026-12-16 — Proveniência do Neo: clean-room (fechada)

Decisão do desenvolvedor, em resposta à `N0.A1.M2`. O Neo é escrito **sem ler
o código do emulador C++/Citra/Azahar**. Consequências permanentes:

- fontes de conhecimento: documentação pública (hardware, formatos,
  serviços), pesquisa publicada e testes;
- o binário do Epiphyllum C++ é usado **apenas** como oráculo de execução em
  teste diferencial (mesma ROM, mesma entrada, comparação de frames e áudio);
  ler o código do C++ para escrever módulos do Neo é proibido;
- a licença fica em aberto e pertence à `N0.A2`: com clean-room, licença
  própria (ex.: MIT/Apache-2.0) é possível; a escolha é explícita do
  desenvolvedor.
- atribuição: pesquisa de terceiros usada no desenvolvimento continua
  documentada e preservada, mesmo em clean-room.

### 2026-12-16 — Vulkan e FSR 3 são requisitos permanentes (desenvolvedor)

Decisão do desenvolvedor, aplicada como emenda à governança em 2026-12-16:

- **Vulkan é cidadão de primeira classe** no Neo: paridade de features, testes
  e validação com OpenGL. Divergência deliberada em relação ao Legacy, onde os
  cenários Vulkan foram adiados ao RC.
- **Frame generation da linha FSR 3 é requisito do primeiro alpha**, entregue
  por um interposer de apresentação moderno e limpo. Justificativa do
  desenvolvedor: a feature é extremamente atrelada ao código (apresentação,
  pacing, filas, jitter, dados de câmera, composição de UI, contagem de
  imagens) e encaixá-la depois significaria refazer a apresentação.
- Regras permanentes em `AGENTS.md` §7; pesquisa em
  `docs/fsr3_frame_generation.md`; roadmap ajustado (`N0.A3`, `N1.A4`,
  `N4.A5`, `N6.A1` e a definição do Neo Alpha/Beta 1).

### 2026-12-16 — Pesquisa web: linha FSR 3 em dezembro de 2026

Etapa 2 do fluxo de dúvida (`AGENTS.md` §4). Fontes completas em
`docs/fsr3_frame_generation.md`. Resumo do que foi apurado:

- "FSR 3" é hoje uma família dentro do **AMD FSR SDK 2.4** ("Redstone",
  28/10/2026): Upscaling 4.1.2 (ML), Frame Generation 4.0.2 (ML, exige RDNA 4 e
  Windows 11) e a linha analítica **3.1.6/3.1.7** como fallback universal; a
  API escolhe o caminho sozinha.
- **Vulkan alcançou paridade de features com DX12 no SDK 2.4**; a integração em
  Vulkan é por binários/SDK integrados à aplicação, não por melhoria de driver.
- O mecanismo moderno é a **substituição de `VkSwapchainKHR`** com ponteiros
  de substituição (`vkGetSwapchainImagesKHR`, `vkAcquireNextImageKHR`,
  `vkQueuePresentKHR`, `vkSetHdrMetadataEXT`, `create/destroy FFXAPI`,
  `getLastPresentCount`), **quatro filas explícitas** (jogo, compute assíncrono,
  apresentação, aquisição de imagem), duas threads internas de pacing/UI e
  composição de UI atribuída a uma fila.
- Requisitos de dados: ordem de chamada obrigatória (`ffxConfigure` →
  PrepareV2 → dispatch) e **dados de câmera obrigatórios** no PrepareV2.
- Frame rate mínimo de entrada: 60 FPS (analítica) e 30 FPS (ML); abaixo disso
  há artefatos — registrado como reforço de que frame generation não substitui
  corrigir desempenho.
- **Licença:** os fontes dos efeitos são MIT; os binários assinados do SDK
  (`Kits/FidelityFX/signedbin/`) têm licença AMD mais restritiva (redistribuição
  binária, sem reverse engineering). Há divergência pública de leitura sobre os
  binários; a auditoria entra na `N0.A2`.
- **Linux/Android:** sem suporte oficial (issue #85 aberta desde 2024). Caminhos
  não oficiais documentados: fork Linux (frame interpolation por swapchain
  explicitamente não suportada), patch macOS/MoltenVK e uma camada Vulkan
  genérica de interposição (MIT) que prova o caminho "interposer".
- Consequência para o Neo: em Linux/Android, compilar os **fontes MIT** do SDK
  e escrever a própria camada de substituição de swapchain, usando a API da AMD
  como especificação.

### 2026-12-16 — Licença do Neo: `MIT OR Apache-2.0` (fechada)

Decisão do desenvolvedor ao autorizar a `N0.A2`. O Neo é licenciado como
**`MIT OR Apache-2.0`**, titularidade declarada `N0.A2`.

Consequências permanentes:

- arquivos `LICENSE-MIT`, `LICENSE-APACHE` e `NOTICE` passam a integrar o
  repositório;
- política de contribuição: salvo declaração contrária, contribuições ficam
  sob os mesmos termos duplos;
- arquivos Rust devem usar `SPDX-License-Identifier: MIT OR Apache-2.0`
  quando possível, sem sobrescrever avisos de terceiros;
- artefatos de terceiros, notadamente AMD FSR SDK, não são relicenciados por
  esta escolha; a auditoria está em `docs/fsr3_license_audit.md`;
- enquanto `N0.A3` não for fechada, a licença autoriza código próprio, mas a
  governança ainda limita o trabalho permitido a governança, arquitetura e
  ferramental de teste.

### 2026-12-16 — Arquitetura-alvo do Neo (fechada)

Decisão do desenvolvedor ao autorizar a `N0.A3`.

- Janela e eventos: **`winit`**.
- GUI: **`egui`** e **`egui-winit`**, sem usar `eframe` como controlador
  principal.
- OpenGL: **`glutin`** + **`glow`**.
- Vulkan: **`ash`**, para controle de swapchain e filas exigidas pelo AMD FSR.
- Áudio: **`cpal`**.
- Plataforma: frontends desacoplados para mobile futuro e libretro.
- Documentos normativos: `docs/architecture.md`, `docs/presentation.md`,
  `docs/testing.md` e `docs/migration.md`.

Consequência permanente: a apresentação é camada própria e o núcleo não depende
de host, GUI, Vulkan, OpenGL ou Android.

### 2026-12-16 — Legacy como base absoluta e fluxo de dúvida

Decisão do desenvolvedor, aplicada como emenda à `N0.A1` (governança). O
repositório Legacy (Epiphyllum C++, `~/Projetos/C++/Epiphyllum`) é a base
filosófica e técnica **absoluta** do Neo. Em qualquer dúvida, o fluxo
obrigatório é, nesta ordem:

1. pesquisar no repositório Legacy (`STATE.md`, `TODO.md`, `docs/`, testes,
   chaves de configuração, histórico de commits);
2. pesquisar na Web (documentação pública, pesquisa publicada, projetos de
   referência);
3. perguntar ao desenvolvedor.

A emenda convive com o clean-room porque a pesquisa no Legacy é de
**conhecimento**: ler documentação, decisões, testes, especificações e
comportamento observado é permitido e obrigatório; transcrever código-fonte
continua proibido. Dúvida que só se resolva lendo código-fonte vai direto para
a etapa 3. Registrada em `AGENTS.md` §4 e no `README.md`.

## Histórico da ação N0.A1

| Microação | Resultado | Commit |
|---|---|---|
| N0.A1.M1 | Estrutura de governança criada e repositório inicializado | `9b6aeb9` |
| N0.A1.M2 | Charter apresentado; proveniência decidida em clean-room; licença mantida em aberto para a `N0.A2` | `f55debb` |
| N0.A1.M3 | Coerência `AGENTS.md` ↔ `TODO.md` ↔ `STATE.md` ↔ `.local_todo.md` verificada | `f55debb` |
| N0.A1 (emenda 1) | Legacy definido como base filosófica e técnica absoluta; fluxo de dúvida Legacy → Web → desenvolvedor | `860ae04` |
| N0.A1 (emenda 2) | Vulkan e frame generation (linha FSR 3) definidos como requisitos permanentes; pesquisa web registrada em `docs/fsr3_frame_generation.md`; roadmap ajustado | `0bd8021` |
| N0.A1.M4 | Registros corrigidos: commit da emenda 2, status do README e intenção de licença para `N0.A2` | neste commit |

### Validação da N0.A1

- `grep` de conferência: apenas uma ação ativa por vez nos documentos; a fase
  `N0` tem exatamente as ações declaradas em `TODO.md`; nenhuma referência a
  ação ou microação inexistente; numeração `N0.A1.M*` sem colisão com o
  roadmap C++.
- Regra de push condicionada ao remote, e o registro local de fechamento
  aceito enquanto não há remote.
- Nenhum código criado, coerente com o charter ainda incompleto (licença).
- `N0.A1.M4`: `git diff --check` limpo; apenas `.local_todo.md`, `README.md` e
  `STATE.md` alterados; `N0.A2` não iniciada; a licença `Dual MIT OR
  Apache-2.0` permanece apenas como intenção registrada.

## Histórico da ação N0.A2

| Microação | Resultado | Commit |
|---|---|---|
| N0.A2.M1 | Ação aberta; licença `MIT OR Apache-2.0` e titularidade `N0.A2` registradas; auditoria obrigatória definida | `a6f43ec` |
| N0.A2.M2 | Auditoria do AMD FSR SDK registrada; fontes MIT, DLLs assinadas e obrigação do loader separadas; impacto em Linux/Android documentado | `e1c887d` |
| N0.A2.M3 | Licença materializada: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `docs/licenses.md` e seção de licença no README | `2c27dde` |
| N0.A2.M4 | Validação final e conclusão da ação: roadmap, documentos e arquivos legais coerentes; nenhum código criado | `71f3ecf` |

## Histórico da ação N0.A3

| Microação | Resultado | Commit |
| N0.A3.M1 | Ação aberta; escopo arquitetural e decisões obrigatórias registradas | `71021e2` |
| N0.A3.M2 | Pesquisa de stack registrada em `docs/architecture_research.md`; `wgpu` avaliado como insuficiente para o controle de swapchain exigido pelo interposer | `8ecec97` |
| N0.A3.M3 | Stack escolhido: `winit`, `egui`/`egui-winit`, `glutin`/`glow`, `ash`, `cpal`; frontends desacoplados para mobile e libretro | `5f24022` |
| N0.A3.M4 | Mapa de crates alvo e regras de dependência registrados em `docs/architecture.md`; nenhum crate criado | `b381a7f` |
| N0.A3.M5 | Apresentação, filas explícitas, interposer AMD FSR, captura, fallback e métricas definidos em `docs/presentation.md` | `0bf16ce` |
| N0.A3.M6 | Vertical slice, manifesto diferencial, métricas, artefatos proibidos e gates de qualidade definidos em `docs/testing.md` | `d947c88` |
| N0.A3.M7 | Contrato de migração, convivência, save states, cache de shader e critério de cutover definidos em `docs/migration.md` | `cc80d96` |
| N0.A3.M8 | Validação final e conclusão da ação: roadmap, README e documentos arquiteturais coerentes; nenhum código criado | neste commit |

## Histórico da fase N1

| Ação | Microação | Resultado | Commit |
|---|---|---|---|
| N1.A1 | M1 | Ação aberta; escopo do workspace e restrições de build registradas | neste commit |

## Pendências e riscos

- **Paridade nunca fecha:** risco clássico de rewrite. Mitigação já registrada
  em `AGENTS.md`: teste diferencial contra o C++ como oráculo, ledger de
  compatibilidade por título e vertical slice demonstrável em prazo curto
  (boot → homescreen → um jogo jogável).
- **Drift de ritmo:** sem cadência mínima, o projeto paralelo morre. Um
  trimestre sem microação concluída é sinal de drift e deve ser registrado.
- **Contaminação de proveniência:** escolher proveniência no meio do caminho é
  o pior caso; a decisão é binária e precisa ser explícita.
- **Migração de dados:** config, ajustes por jogo, cache de shaders, save
  states e `EMU_DATA_DIR` precisam de contrato definido cedo (`N0.A3`).

## Ponto exato de parada

A fase `N0` está fechada localmente. A ação ativa é `N1.A1`: construir o
workspace Rust, fixar toolchain e lint, criar o primeiro crate mínimo e fechar
a ação com validação completa.