# Migração de dados, convivência e cutover

Data: 2026-12-16.

Ação: `N0.A3`.

Este documento define como o Neo convive com o Epiphyllum C++ e como os dados
do usuário serão tratados durante a transição.

## 1. Princípios

1. **Sem destruição.** O Neo nunca apaga nem sobrescreve dados do Legacy sem
   confirmação explícita do usuário.
2. **Diretórios separados na convivência.** Neo e Legacy não compartilham
   estado interno, cache ou configuração ativa.
3. **Leitura documental, não leitura de código.** A migração é derivada de
   comportamento documentado, não de transcrição do código C++.
4. **Save states não são migrados inicialmente.** O formato depende da máquina
   interna e não pode comprometer o clean-room.
5. **Rollback possível.** Remover o Neo não deve impedir o uso do Legacy.
6. **Identidade final ainda é decidida antes da distribuição.** A `N8.A2`
   decide os identificadores finais.

## 2. Domínios de dados

| Domínio | Origem Legacy | Destino Neo | Política |
|---|---|---|---|
| Configuração global | diretório de dados do Legacy | diretório separado do Neo | importar por escolha do usuário, preservando origem |
| Configuração por jogo | diretório de dados do Legacy | diretório separado do Neo | importar escopos, sem ressignificar chaves desconhecidas |
| Saves de jogo 3DS | área de saves do Legacy | área de saves do Neo | importar somente quando o título for suportado; não sobrescrever sem confirmação |
| NAND/system data | dados do Legacy | dados do Neo | importar se necessário para boot; versão e hashes registrados |
| Cache de shader | cache do Legacy | cache do Neo | **não migrar**; começar vazio para evitar incompatibilidade |
| Save states | estados do Legacy | estados do Neo | **não migrar** nesta fase |
| Logs | logs do Legacy | logs do Neo | preservar leitura opcional para diagnóstico |
| Configurações de frontend | frontend Legacy | frontend Neo | importar apenas preferências com equivalente documentado |
| Lista de ROMs/caminhos | frontend Legacy | frontend Neo | importar caminhos, sem copiar ROMs |

## 3. Configuração e ajuste por jogo

O contrato de configuração do Neo deve:

- ter escopos global e por jogo;
- permitir herança explícita, equivalente a `/use_global`;
- validar valores e cair para default determinístico quando inválido;
- não reutilizar chaves persistentes com significado diferente;
- ler configuração antiga sem alterá-la;
- registrar origem e versão de cada valor importado;
- permitir desfazer a importação removendo o diretório do Neo.

A importação é um adaptador de frontend/host, não um processo do núcleo.

## 4. Diretórios e identidade

O Legacy usa atualmente a identidade documentada em seu projeto:

- diretório de dados `epiphyllum-emu`;
- Android vanilla `org.epiphyllum.emu`;
- macOS bundle `Epiphyllum.app`, identificador `org.epiphyllum.emu`;
- sabor Google Play permanece `io.github.lime3ds.android` até a RC.

Para o Neo:

- a vertical slice deve usar um diretório separado e versionado;
- o Neo deve conseguir detectar os diretórios documentados do Legacy para
  importação opcional;
- no Android, um `applicationId` igual substituiria o app do Legacy; a
  identidade final exige decisão explícita do desenvolvedor na `N8.A2`;
- nenhuma identidade final é anunciada antes do cutover.

## 5. Comportamento de boot e migração

Quando o Neo encontrar dados do Legacy:

1. não alterar o diretório de origem;
2. oferecer importação explícita;
3. registrar o que foi importado e o que foi ignorado;
4. manter um modo "somente leitura" para diagnóstico;
5. avisar quando save states ou cache de shader não forem migrados.

Quando não encontrar dados do Legacy, o Neo cria seu próprio diretório.

## 6. Critério de paridade e substituição

O cutover só pode ser considerado quando, no mínimo:

- a vertical slice C1–C7 estiver completa;
- os títulos-alvo medidos tiverem ledger de compatibilidade;
- OpenGL e Vulkan tiverem paridade de features, testes e validação;
- frame generation tiver caminho funcional e fallback validado;
- o teste diferencial contra o Legacy tiver sido executado;
- o contrato de dados estiver implementado;
- a identidade de distribuição estiver decidida;
- a licença e o inventário de terceiros estiverem auditados;
- o desempenho atender às metas registradas.

Nenhum anúncio de "substituição" ocorre antes da paridade medida.

## 7. Plano de descontinuação do Legacy

A descontinuação será em fases:

1. **Coexistência:** Legacy distribui, Neo se desenvolve em diretório separado.
2. **Migração opcional:** usuários podem importar dados sem perder o Legacy.
3. **Paridade medida:** títulos-alvo validados no Neo.
4. **Cutover:** decisão do desenvolvedor após prova e validação de empacotamento.
5. **Manutenção do Legacy:** encerramento definido no `N9.A1`, sem remoção
   apressada de identidade ou dados.

## 8. Riscos

- **Colisão de identidade Android:** usar o mesmo `applicationId` pode
  substituir o app Legacy; a decisão final precisa considerar convivência.
- **Cache incompatível:** migrar cache de shader pode causar falhas visuais.
- **Save states incompatíveis:** prometer migração sem formato próprio
  comprometeria depuração e confiança.
- **Chave persistente:** reutilizar nome com outro significado quebra
  configuração existente.
- **Dados do usuário:** nenhum dado de usuário pode ser usado como artefato de
  teste.

## 9. Fontes

- [`architecture.md`](architecture.md)
- [`testing.md`](testing.md)
- [`licenses.md`](licenses.md)
- [`fsr3_license_audit.md`](fsr3_license_audit.md)
- Documentação pública do Legacy sobre identidade de distribuição e migração.
- [`../TODO.md`](../TODO.md)
</content>