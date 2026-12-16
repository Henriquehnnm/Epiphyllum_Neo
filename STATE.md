# STATE.md — Estado atual (Epiphyllum Neo)

Este arquivo registra o estado real do Neo, as decisões tomadas, as validações
executadas e o ponto exato de retomada. Ele não substitui o roadmap em
`TODO.md` nem as regras em `AGENTS.md`.

## Posição atual

- Fase: N0 — Governança, charter e arquitetura-alvo
- Ação: N0.A1 — Inicializar a governança do Neo (concluída nesta sessão,
  aguardando confirmação do desenvolvedor)
- Microação: N0.A1.M3 — Validar a coerência da governança
- Ponto de parada: `N0.A1` concluída e commitada. A próxima ação é `N0.A2`
  (licença do Neo), que exige decisão explícita do desenvolvedor; a `N0.A3`
  (arquitetura e vertical slice) vem depois, também nesta fase.
- Branch: `master` (local; **sem remote configurado**)
- Situação: repositório criado em 2026-12-16, governança inicializada e
  coerente, proveniência fechada em clean-room, nenhum código ainda.

## Progresso

- Repositório criado em `~/Projetos/Rust/Epiphyllum_Neo`.
- Governança criada no modelo do Epiphyllum C++ (`AGENTS.md`, `TODO.md`,
  `STATE.md`, `.local_todo.md`), adaptada a um projeto greenfield em Rust.
- Proveniência decidida: **clean-room**; teste diferencial por execução do
  binário C++.
- Ação ativa: nenhuma — `N0.A1` concluída, aguardando confirmação.
- Nenhum commit de código: a licença (`N0.A2`) ainda não foi escolhida.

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

### 2026-12-16 — Licença do Neo: aberta (`N0.A2`)

O desenvolvedor optou por decidir a licença depois, já com o clean-room
fechado. Enquanto a licença não for escolhida, o trabalho permitido continua
sendo governança, documentação, arquitetura e ferramental de teste — nunca
código de emulação publicável.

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
| N0.A1 (emenda) | Legacy definido como base filosófica e técnica absoluta; fluxo de dúvida Legacy → Web → desenvolvedor registrado em `AGENTS.md` §4, `README.md` e `STATE.md` | pendente |

### Validação da N0.A1

- `grep` de conferência: apenas uma ação ativa por vez nos documentos; a fase
  `N0` tem exatamente as ações declaradas em `TODO.md`; nenhuma referência a
  ação ou microação inexistente; numeração `N0.A1.M*` sem colisão com o
  roadmap C++.
- Regra de push condicionada ao remote, e o registro local de fechamento
  aceito enquanto não há remote.
- Nenhum código criado, coerente com o charter ainda incompleto (licença).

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

`N0.A1` concluída e commitada; `TODO.md` marcado. Aguardando confirmação do
desenvolvedor para seguir. Próxima ação: `N0.A2` — escolher a licença do Neo,
já com o clean-room fechado. Depois dela, `N0.A3` — arquitetura (backends,
frontend, áudio, divisão em crates), vertical slice (boot → homescreen → um
jogo jogável) e o contrato de migração de dados.