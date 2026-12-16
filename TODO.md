# TODO.md — Roadmap de implementação

Este arquivo define o roadmap macro do Neo em **Fases → Ações**. As microações
da ação ativa pertencem exclusivamente a `.local_todo.md`.

## Regras do roadmap

- Uma ação só pode ser iniciada depois que a anterior for concluída e
  confirmada pelo desenvolvedor.
- Apenas uma ação fica ativa por vez.
- Cada ação ativa tem suas microações atômicas registradas em `.local_todo.md`.
- Uma ação é marcada como concluída somente após sua validação completa.
- O fechamento de uma fase exige push e registro em `STATE.md`, conforme
  `AGENTS.md`. Sem remote configurado, o push é substituído por registro local.
- Este arquivo não contém microações nem listas de execução. Os detalhes de
  execução pertencem a `.local_todo.md`; as decisões, a `STATE.md`.

## Alinhamento macro

O Neo reusa o alinhamento de Betas do Epiphyllum como espelho de qualidade,
com entregas próprias:

- **Neo Beta 1**: núcleo confiável — boot, homescreen e um jogo comercial
  jogável de ponta a ponta, com teste diferencial contra o C++.
- **Neo Beta 2**: paridade medida nos títulos-alvo (Xenoblade Chronicles 3D e
  Sonic & All-Stars Racing Transformed), com os mesmos limites de queda de
  quadros do C++.
- **Neo Beta 3**: distribuição multiplataforma e migração de dados do
  Epiphyllum.
- **Neo RC/Stable**: candidato a substituição da codebase atual.

## N0 — Governança, charter e arquitetura-alvo

**Objetivo:** estabelecer o workflow do Neo, fechar as decisões de proveniência
e licença e desenhar a vertical slice que define o que "substituir" significa.

**Estado da fase:** em andamento.

- [x] **N0.A1 — Inicializar a governança do Neo**
  - Criar `AGENTS.md`, `TODO.md`, `.local_todo.md` e `STATE.md`.
  - Definir hierarquia Fases → Ações → Microações, regras de commit e o ritmo
    "devagar e sempre".
  - Registrar a decisão do desenvolvedor de criar o Neo em paralelo.
  - Apresentar o charter; proveniência decidida em **clean-room** em
    2026-12-16.

- [ ] **N0.A2 — Escolher a licença do Neo**
  - Definir a licença com o clean-room já fechado (ex.: MIT, Apache-2.0 ou
    dual), e as atribuições de pesquisa de terceiros.
  - Registrar o impacto em distribuição, empacotamento e integrações.
  - **Requer decisão explícita do desenvolvedor.**

- [ ] **N0.A3 — Definir a arquitetura-alvo e a vertical slice**
  - Escolher backends gráficos, frontend, áudio e a divisão em crates.
  - Definir a vertical slice: boot → homescreen → um jogo jogável.
  - Definir o critério de "substituir" e o contrato de migração de dados.

## N1 — Fundação técnica e ferramental

**Objetivo:** workspace Rust, build, lint, CI, observabilidade e o harness de
teste diferencial contra o C++.

- [ ] **N1.A1 — Cargo workspace e build reproduzível**
- [ ] **N1.A2 — Observabilidade: logging, métricas e o harness diferencial**
- [ ] **N1.A3 — CLI mínimo e alvo de teste inicial**

## N2 — CPU ARM11 MPCore

**Objetivo:** interpretador correto e testado, base de todo o resto.

- [ ] **N2.A1 — Decoder ARM/Thumb e testes de vetores**
- [ ] **N2.A2 — Interpretador, mapa de memória e MMU/MPU**
- [ ] **N2.A3 — Timing, exceções e agendador cooperativo**
- [ ] **N2.A4 — Coprocessador CP15 e periféricos essenciais**

## N3 — Sistema, loader e boot

**Objetivo:** carregar títulos e chegar à homescreen do 3DS.

- [ ] **N3.A1 — Loader NCCH/CCI/ELF, title IDs e regiões**
- [ ] **N3.A2 — Serviços HLE mínimos para o boot**
- [ ] **N3.A3 — SDMC virtual e save data**

## N4 — GPU PICA200

**Objetivo:** reproduzir o pipeline gráfico do New 3DS, com prova por teste
diferencial de frames contra o C++.

- [ ] **N4.A1 — Processador de command lists e memoria de vídeo**
- [ ] **N4.A2 — Rasterização e fixed-function (luz de vértice, blending)**
- [ ] **N4.A3 — Tradução de shader para o backend alvo**
- [ ] **N4.A4 — Apresentação e composição das telas**

## N5 — Áudio, entrada e temporização

**Objetivo:** DSP de áudio, mistura, entrada e relógios.

- [ ] **N5.A1 — DSP: ADPCM/AAC e mistura**
- [ ] **N5.A2 — Entrada, timing e sincronização de áudio**

## N6 — Frontend e configuração

**Objetivo:** interface utilizável, configuração persistente e ajuste por jogo.

- [ ] **N6.A1 — Frontend e configuração persistente**
- [ ] **N6.A2 — Ajustes por jogo, hotkeys e ferramentas de debug**

## N7 — Compatibilidade comercial

**Objetivo:** paridade nos títulos-alvo, medida e registrada.

- [ ] **N7.A1 — Ledger de compatibilidade e primeiro título jogável**
- [ ] **N7.A2 — Paridade nos títulos-alvo com metas de FPS**

## N8 — Distribuição e migração

**Objetivo:** empacotamento e o caminho de migração de dados do Epiphyllum.

- [ ] **N8.A1 — Empacotamento desktop e Android**
- [ ] **N8.A2 — Contrato de migração de dados do Epiphyllum**

## N9 — Substituição da codebase

**Objetivo:** decidir e executar o cutover, com convivência documentada.

- [ ] **N9.A1 — Critério de cutover e plano de descontinuação do C++**
- [ ] **N9.A2 — Execução do cutover**