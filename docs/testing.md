# Vertical slice, teste diferencial e observabilidade

Data: 2026-12-16.

Ação: `N0.A3`.

Este documento define como o Neo prova que uma microação está correta e como a
vertical slice será medida. Ele substitui a falta de critério de qualidade do
repositório inicial.

## 1. Vertical slice de referência

A vertical slice do Neo é:

```text
carregar um título 3DS
  -> iniciar CPU ARM11 e memória
  -> executar serviços mínimos de boot
  -> chegar à homescreen
  -> lançar um jogo comercial
  -> apresentar suas telas com entrada e áudio
  -> executar o mesmo cenário no Legacy
  -> comparar frames, comandos e áudio
```

Checkpoints mensuráveis:

1. **C1 — Identificar título**
   - Loader aceita o título;
   - metadados, regiões e hashes ficam disponíveis.

2. **C2 — Executar ARM11**
   - decoder e interpretador passam vetores conhecidos;
   - memória e exceções têm testes.

3. **C3 — Boot até a homescreen**
   - serviços HLE mínimos iniciam o sistema;
   - sem modo de vídeo ainda é aceitável, com vídeo de teste.

4. **C4 — Lançar jogo**
   - um título comercial carrega e produz áudio/vídeo;
   - entrada determinística afeta o jogo.

5. **C5 — Apresentação validada**
   - layout das telas, filtros e captura usam a mesma composição;
   - OpenGL e Vulkan seguem o mesmo contrato.

6. **C6 — Prova diferencial**
   - mesmo título, mesma entrada e configuração;
   - frames e áudio comparados com o Legacy;
   - diferenças registradas por culpa, não apenas por hash.

7. **C7 — Frame generation demonstrável**
   - caminho Vulkan com fallback;
   - métrica separa frame real e interpolado.

## 2. Estratégia de testes

### 2.1 Unitários

- Um teste por invariante de módulo.
- Vetores conhecidos sempre que existirem.
- `Result` em vez de `panic` no caminho de execução.
- Nenhum teste depende de GPU quando a lógica for CPU.

### 2.2 Integração

- Cada vertical slice deve ter um executável reproduzível.
- Testes de apresentação relevantes precisam rodar sem GPU quando possível.
- Casos deGPU usam captura sintética e fixtures.

### 2.3 Diferença com o Legacy

O teste diferencial é obrigatório quando houver oráculo.

Regras:

- Executar Neo e Legacy como processos separados.
- Nunca ler código-fonte do Legacy para escrever testes.
- Comparar frames por índice e áudio por amostra.
- Ausência do oráculo gera resultado explícito, nunca sucesso silencioso.

### 2.4 Dependência do movie do Legacy

O playback de `.ctm` do Legacy está documentado como não confiável. O Neo não
pode depender dele.

O harness do Neo usará uma destas formas:

- replay próprio de entrada;
- captura manual com manifesto;
- fixtures sintéticos com hashes conhecidos.

A escolha precisa ficar registrada no manifesto de cada comparação.

## 3. Manifesto diferencial

Todo caso diferencial precisa de um manifesto externo, versionado:

```text
title_id, title_name, title_hash
rom_path ou rom_hash
legacy_binary, legacy_commit
neo_binary, neo_commit
backend,layout,resolution,filter,audio_config
input_source,input_hash
frame_indices ou capture_window
comparison_mode
known_limitations
```

Regras:

- ROMs, dumps, saves e artefatos brutos nunca entram no Git.
- O manifesto guarda hashes e caminhos, não conteúdo.
- Cada comparação precisa indicar tolerância e método.

## 4. Métricas de desempenho

O relatório deve calcular, usando **frames reais**:

- FPS médio por tempo gravado;
- `p50`, `p95`, `p99`;
- `1% low`;
- `0.1% low`;
- frame time máximo;
- stdev;
- tempo de apresentação e latência quando houver frame generation.

Regras:

- O tempo de trabalho da emulação exclui frame limiter e vsync.
- Frame interpolado nunca conta como frame real.
- Eventos de stall, compilação de shader e cache são registrados.
- Ambiente, build, cenário e limitações ficam no resultado.

## 5. Cenários iniciais de medição

A arquitetura de teste deve suportar:

- controle de baixo custo para detectar gargalo de CPU;
- cenários de movimento, porque cena parada esconde stall;
- cenários com e sem filtros;
- cenários OpenGL e Vulkan;
- cenários com frame generation desligada como referência;
- cenários com suporte e sem suporte para provar fallback.

Os títulos-alvo do roadmap são Xenoblade Chronicles 3D e Sonic & All-Stars
Racing Transformed. Os cenários detalhados serão fixados quando o núcleo
executá-los.

## 6. Gates de qualidade

Uma microação só está pronta quando:

1. o resultado existe e é verificável;
2. testes e verificações relevantes passam;
3. métricas ou logs não foram inventados;
4. `STATE.md` registra o resultado;
5. o commit contém apenas a mudança da microação;
6. nenhum artefato proibido foi commitado.

## 7. Artefatos proibidos

Nunca commitar:

- ROMs;
- saves;
- dumps de memória;
- arquivos de configuração de usuário;
- cache de shader;
- capturas brutas;
- binários de teste;
- dados de terceiros sem inventário e licença.

## 8. Ferramentas futuras

- `doctor`: ambiente, toolchain e capacidades.
- `difftest`: manifesto, execução e comparação.
- `perf-report`: leitura de telemetria e cálculo de métricas.
- `validate-rom`: metadados e hashes, sem distribuir dados.

A escolha das bibliotecas de CLI e serialização entra na `N1.A3`.

## 9. Critério de pronto do N1

Ao final da `N1`, o harness precisa estar pronto para:

- gerar um frame sintético;
- registrar telemetria real/interpolado;
- executar um smoke test do CLI;
- comparar uma fixture sintética;
- recusar manifesto inválido sem falhar silenciosamente.

## 10. Fontes

- [`architecture.md`](architecture.md)
- [`presentation.md`](presentation.md)
- [`../STATE.md`](../STATE.md)
- [`licenses.md`](licenses.md)
</content>