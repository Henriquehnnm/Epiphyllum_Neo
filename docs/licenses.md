# Licenças e proveniência do Epiphyllum Neo

Data: 2026-12-16.

Ação: `N0.A2`.

Este documento registra a política legal e de proveniência do Neo. Ele
substitui a ausência de licença do repositório inicial e serve de referência
para distribuição, empacotamento e auditoria futura.

## 1. Licença do Neo

- **Titularidade:** `N0.A2`.
- **SPDX:** `MIT OR Apache-2.0`.
- **Arquivos:**
  - [`LICENSE-MIT`](../LICENSE-MIT);
  - [`LICENSE-APACHE`](../LICENSE-APACHE);
  - [`NOTICE`](../NOTICE).

O destinatário escolhe MIT ou Apache-2.0. Não é necessário cumprir as duas.

A escolha de `MIT OR Apache-2.0` segue a convenção do ecossistema Rust e
mantém compatibilidade ampla:

- projetos que precisam de concessão expressa de patentes podem escolher
  Apache-2.0;
- projetos com restrições de compatibilidade GPLv2 podem usar a parte MIT;
- crates, ferramentas e documentação do ecossistema Rust reconhecem a
  expressão SPDX.

## 2. Contribuições

Salvo declaração explícita em contrário, contribuições intencionais para o
Neo são licenciadas sob os mesmos termos `MIT OR Apache-2.0`, sem cláusulas
adicionais.

Isso segue a Seção 5 da Apache-2.0 e evita acrescentar um CLA sem decisão
explícita do desenvolvedor.

Para arquivos Rust novos, a intenção é usar um identificador SPDX no cabeçalho
do arquivo, no formato:

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
```

Arquivos de terceiros, arquivos gerados e material com exigência específica de
aviso não devem receber o identificador do Neo enquanto sua licença original
não estiver resolvida.

## 3. Proveniência e clean-room

O Neo é clean-room. Este repositório não contém código-fonte do Epiphyllum em
C++, Citra ou Azahar.

Consequências permanentes:

- fontes de conhecimento: documentação pública, pesquisa publicada e testes;
- o binário do Epiphyllum C++ é oráculo de execução diferencial;
- nenhum código do Legacy é copiado, traduzido ou transcrito;
- dúvidas só resolvíveis por código-fonte do Legacy vão ao desenvolvedor.

A atribuição de terceiros é preservada mesmo sem uso de código. Qualquer
consulta a documentação, papers ou projetos de referência relevante ao produto
deve ser registrada com fonte e data.

## 4. Inventário de terceiros

Nenhuma dependência de runtime foi introduzida até esta ação. O primeiro
crate só deve ser criado quando a `N1.A1` for executada.

O único componente de terceiros já auditado é o **AMD FSR SDK**. A auditoria
está em [`fsr3_license_audit.md`](fsr3_license_audit.md).

Resumo operacional:

| Artefato | Licença/restrição | Tratamento no Neo |
|---|---|---|
| Fontes MIT do SDK | MIT | Podem ser estudados, compilados e atribuídos; mantidos fora da licença do Neo |
| Headers do SDK | Termos publicados pela AMD | Deverão ter inventário e versão fixados antes da integração |
| DLLs assinadas AMD | Termo AMD de redistribuição binária, sem engenharia reversa | Não são código do Neo; distribuição separada e com avisos |
| Integração oficial SDK 2.4 | Exige loader e DLLs assinadas | Documentada como caminho oficial distinto da implementação própria |

## 5. Regras de distribuição

- Nenhuma DLL assinada AMD entra na licença do Neo.
- Nenhum binário, ROM, save, dump, cache de shader ou dado de usuário é
  commitado.
- Redistribuição do Neo documenta quais efeitos AMD estão presentes e quais
  caminhos de fallback existem.
- O suporte e a ausência de suporte a GPU/API devem ser exibidos ao usuário,
  sem degradação silenciosa.
- Builds e imagens de terceiros mantêm seus próprios termos e avisos.

## 6. Compatibilidade com a linha FSR

A escolha `MIT OR Apache-2.0` não incorpora nem relicencia o SDK.

Para a linha FSR, o Neo deve separar três coisas:

1. a licença do próprio código Neo;
2. as licenças dos artefatos de terceiros;
3. os termos técnicos de uso oficial do SDK.

Isso é necessário porque a documentação do SDK exige uso do loader assinado na
integração oficial, enquanto o caminho Linux/Android do Neo depende de compilar
fontes MIT e escrever a própria camada de apresentação sobre a API pública.

## 7. Dívidas e pendências

- Fixar e inventory qualquer dependência Rust na `N1.A1`.
- Decidir o tratamento exato de binários assinados na `N0.A3`, `N1.A4` e
  empacotamento.
- Registrar SDKS, modelos e pesos como terceiros antes de distribuí-los.
- Revisar licenças sempre que um novo backend, pré-built asset ou vendor
  entrar no repositório.

Este documento não substitui parecer jurídico. Ele registra a decisão de
engenharia e as restrições técnicas conhecidas para evitar que redistribuição
seja feita sem informação.