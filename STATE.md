# STATE.md — Estado atual (Epiphyllum Neo)

Este arquivo registra o estado real do Neo, as decisões tomadas, as validações
executadas e o ponto exato de retomada. Ele não substitui o roadmap em
`TODO.md` nem as regras em `AGENTS.md`.

## Posição atual

- Fase: N0 — Governança, charter e arquitetura-alvo
- Ação: N0.A1 — Inicializar a governança do Neo
- Microação: N0.A1.M1 — Criar a estrutura de governança (concluída nesta
  sessão)
- Ponto de parada: as decisões do charter (`N0.A2`) dependem do desenvolvedor:
  proveniência (clean-room ou port) e licença consequente. Até essa decisão,
  nenhuma linha de código de emulação deve ser escrita.
- Branch: `master` (local; **sem remote configurado**)
- Situação: repositório recém-criado em 2026-12-16, governança inicializada,
  nenhum código ainda.

## Progresso

- Repositório criado em `~/Projetos/Rust/Epiphyllum_Neo`.
- Governança criada no modelo do Epiphyllum C++ (`AGENTS.md`, `TODO.md`,
  `STATE.md`, `.local_todo.md`), adaptada a um projeto greenfield em Rust.
- Ação ativa: N0.A1.
- Nenhum commit de código: o charter não está fechado.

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

### 2026-12-16 — Pendentes do charter (bloqueiam código de emulação)

1. **Proveniência:** clean-room (sem ler o código do emulador C++/Citra, usando
   documentação, pesquisa publicada e testes) ou port diretamente do código
   existente.
2. **Licença:** consequência da proveniência. Clean-room permite licença
   própria (ex.: MIT/Apache-2.0); port de código GPL mantém a derivação GPL.
3. **Escopo:** confirmado 3DS apenas, sem outros consoles no Neo.
4. **Backends gráficos e frontend:** entram na `N0.A3`, depois do charter.

## Histórico da ação N0.A1

| Microação | Resultado | Commit |
|---|---|---|
| N0.A1.M1 | `AGENTS.md`, `TODO.md`, `STATE.md`, `.local_todo.md`, `README.md` e `.gitignore` criados; repositório inicializado | pendente |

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

Governança do Neo criada e confirmada. O próximo passo é a decisão do
desenvolvedor sobre o charter (`N0.A2`): proveniência e licença. Com a
resposta, `N0.A1` é concluída, marcada em `TODO.md` e a `N0.A3` (arquitetura e
vertical slice) é iniciada com `.local_todo.md` reescrito.