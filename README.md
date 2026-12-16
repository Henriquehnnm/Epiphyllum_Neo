# Epiphyllum Neo

**Epiphyllum Neo** é o rewrite moderno em Rust do emulador Epiphyllum
(Emulador de Nintendo 3DS), mantido em paralelo — o Epiphyllum em C++ continua
como produto de distribuição e não é abandonado.

O Neo roda no próprio ritmo, "devagar e sempre", com um objetivo de longo
prazo: um dia funcionar o suficiente para substituir a codebase atual, com
migração de dados documentada.

## Estado

Governança inicializada em 2026-12-16 (fase `N0`). Nenhum código ainda: a
proveniência está fechada em clean-room, a licença está fechada em
`MIT OR Apache-2.0` e a arquitetura-alvo está definida. A implementação
executável começa na `N1`.

## Documentos de governança

- [`AGENTS.md`](AGENTS.md) — regras permanentes, workflow e restrições.
- [`TODO.md`](TODO.md) — roadmap em fases e ações (`N0`–`N9`).
- [`STATE.md`](STATE.md) — estado real, decisões e ponto de parada.
- [`.local_todo.md`](.local_todo.md) — microações da ação ativa.

## Licença

Licensed under either of

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>);
- MIT license ([`LICENSE-MIT`](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>);

at your option.

SPDX: `MIT OR Apache-2.0`.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you shall be licensed as above, without any
additional terms or conditions.

A política detalhada de proveniência, contribuição, AMD FSR e redistribuição
está em [`docs/licenses.md`](docs/licenses.md).

## Documentos de arquitetura

- [`docs/architecture.md`](docs/architecture.md) — camadas, crates alvo e stack.
- [`docs/presentation.md`](docs/presentation.md) — apresentação, filas, interposer e frame generation.
- [`docs/testing.md`](docs/testing.md) — vertical slice, teste diferencial e métricas.
- [`docs/migration.md`](docs/migration.md) — migração de dados, convivência e cutover.
- [`docs/architecture_research.md`](docs/architecture_research.md) — pesquisa de stack.
- [`docs/fsr3_frame_generation.md`](docs/fsr3_frame_generation.md) — pesquisa de frame generation.
- [`docs/fsr3_license_audit.md`](docs/fsr3_license_audit.md) — auditoria legal do AMD FSR SDK.

## Relação com o Epiphyllum C++

- Repositório C++: `~/Projetos/C++/Epiphyllum` — o **repositório Legacy**, base
  filosófica e técnica absoluta do Neo. Em qualquer dúvida, o fluxo é:
  pesquisar no Legacy → pesquisar na Web → perguntar ao desenvolvedor
  (detalhes em `AGENTS.md` §4; a leitura é de conhecimento, nunca de
  transcrição de código).
- O binário do C++ é o **oráculo de teste diferencial** do Neo: mesmas ROMs,
  mesma entrada, comparação de frames e saída de áudio.
- O Neo não bloqueia nenhuma entrega do C++, e nenhuma entrega do C++ depende
  do Neo.