# AGENTS.md — Echoes

Versão 0.1 | Pré-produção | Idioma de comunicação: português brasileiro

## 1. Missão e autoridade

Echoes é um jogo comercial 2D de plataforma de precisão e investigação, com ficção científica neo-noir e drama psicológico. Rust e Bevy são a base técnica. O desenvolvedor humano é responsável pela direção criativa e aprovação de decisões relevantes; agentes são colaboradores, não diretores.

Antes de trabalhar, leia este arquivo, o GDD e o TDD em `docs/` (inclusive arquivos DOCX, se necessário), as decisões em `docs/adr/`, o manifesto Cargo e o código relevante. Inspecione o estado do Git. Se documentos estiverem ausentes, informe a limitação; não invente requisitos. Instruções explícitas do desenvolvedor prevalecem. Em conflitos entre documentos ou mudanças de escopo, solicite decisão antes de implementar. Propostas documentadas não equivalem a funcionalidades aprovadas ou implementadas.

## 2. Identidade criativa

- Priorize movimentação responsiva, investigação integrada à travessia e narrativa emocional.
- Presente: cidade abandonada, tons frios. Memória: noir monocromático, alto contraste e cor seletiva. Ruptura: geometria fragmentada, perigos sinalizados.
- Noah, Lia e projeto ECHO são referências narrativas provisórias. Preserve a ambiguidade das memórias e diferencie fatos, testemunhos e hipóteses.
- Não altere personagens, final, mecânicas centrais, estilo visual ou escopo comercial sem aprovação.
- Referências como Celeste orientam qualidade, não autorizam copiar código, fases, personagens, áudio ou arte.
- Não introduza combate, multiplayer, monetização adicional ou IA generativa em runtime sem aprovação.

## 3. Stack e arquitetura

Use Rust estável, Cargo e Bevy. Windows e Linux são alvos iniciais. Verifique versões reais em `Cargo.toml`, `Cargo.lock` e `rust-toolchain.toml`; consulte documentação da versão instalada antes de usar APIs. Não atualize dependências ou adicione crates sem justificar necessidade, compatibilidade, licença e custo de manutenção e obter aprovação. Mantenha o lockfile do jogo versionado.

Estrutura pretendida (crie módulos somente quando necessários):

```text
src/
  main.rs
  player/          # input, movimento e estados
  physics/         # integração e colisões
  world/           # salas, tiles e realidades
  investigation/   # pistas, hipóteses e desbloqueios
  narrative/       # diálogos e eventos
  presentation/    # câmera, animação, áudio, UI
  save/            # persistência
assets/
tests/
docs/
  adr/
AGENTS.md
```

- Use plugins Bevy por domínio; mantenha `main.rs` como composição da aplicação.
- Componentes representam dados; sistemas implementam comportamento; recursos representam estado compartilhado quando apropriado.
- Declare dependências e ordem dos sistemas quando relevantes. Não dependa da ordem incidental do scheduler.
- Separe lógica de gameplay da apresentação; prefira funções puras para regras testáveis sem janela.
- Use IDs estáveis para salas, pistas e diálogos; não persista IDs de entidades ECS.
- Evite abstrações especulativas, microserviços e engine própria.

## 4. Rust e segurança

- Prefira empréstimos e slices a cópias quando adequados. `clone()` não é proibido, mas não deve mascarar problemas de ownership.
- Use `Result` para falhas recuperáveis e `Option` para ausência legítima; não silencie erros com valores padrão sem justificativa.
- Evite `unwrap`, `expect` e `panic!` em caminhos recuperáveis de produção. Invariantes e testes podem justificá-los.
- Não introduza `unsafe` sem aprovação, contrato de segurança documentado e testes apropriados.
- Prefira enums para estados mutuamente exclusivos, tipos claros e APIs pequenas. Use nomes de código em inglês; documentação de projeto em português.
- Não introduza dependências circulares, estado global mutável desnecessário ou sincronização sem necessidade.
- Não bloqueie o loop do jogo com I/O pesado; trate falhas de assets e persistência explicitamente.

## 5. Invariantes de gameplay

A simulação usa inicialmente timestep fixo de 60 Hz, independente da renderização. Capture input por frame e preserve comandos de borda até seu consumo no tick; não repita um comando de dash em vários ticks.

Ordem pretendida: input → temporizadores → intenção de troca → validação da troca → movimento → colisões → perigos/checkpoints → eventos.

- Movimento: corrida, pulo variável, dash multidirecional, wall jump, coyote time, jump buffer e respawn rápido, conforme marco atual.
- Parâmetros iniciais: coyote time 100 ms, jump buffer 120 ms, dash 150 ms. São valores de ajuste, não regras finais; centralize em configuração.
- Colisão AABB contra tiles; resolva eixos de forma consistente e previna tunneling em dash por varredura ou subpassos limitados.
- Echo Shift: troca atômica no tick, preservando impulso; valide sobreposição na realidade destino. Se bloqueada, mantenha realidade e velocidade e emita feedback. Esta é a regra inicial proposta no TDD, sujeita a playtest.
- Objetos comuns existem em ambas as realidades; colisões respeitam a máscara de realidade. Efeitos visuais não alteram a física nem ocultam perigos.
- Respawn restaura posição, realidade e estado de movimento do checkpoint.
- Não introduza aleatoriedade não sinalizada em desafios de precisão. Não prometa determinismo bit a bit entre plataformas.

## 6. Investigação, fases e persistência

- Pistas têm origem, contexto e confiabilidade. Hipóteses usam regras explícitas, não geração por IA em runtime.
- Coleta e desbloqueios devem ser idempotentes. Hipóteses incorretas não causam punição permanente; pistas essenciais são recuperáveis.
- Investigações devem desbloquear caminhos ou revelar informação relevante; não invente pistas ou spoilers sem autorização.
- Valide referências, spawn, saída, checkpoints e dados de fase na importação. LDtk é candidato, não dependência obrigatória já aprovada.
- Separe texto localizado da lógica. Diário pode pausar a simulação conforme regra inicial de UX.
- Saves versionados, com tratamento de corrupção, backup e substituição segura por plataforma; não salvar durante transições. Não sobrescreva saves reais em testes.

## 7. Arte, áudio e acessibilidade

- Resolução virtual inicial 320×180, filtragem nearest e escala inteira quando possível; validar legibilidade.
- Preserve silhuetas de plataformas e perigos; cor nunca deve ser o único indicador.
- Preveja teclado e controle remapeáveis, legendas, volumes separados e redução de flashes/tremor. Implemente conforme escopo do marco.
- Use placeholders no protótipo. Não gere ou importe assets definitivos sem aprovação de direção artística e verificação de licença.
- Registre origem, autoria, licença e uso de assets de terceiros ou gerados por IA. Não presuma direitos comerciais. Não envie material privado a serviços externos sem autorização.

## 8. Desempenho e testes

Meta inicial: 60 FPS estáveis (16,67 ms por frame), em hardware de referência ainda a definir. Meça builds release e registre hardware, cenário, método, frame time e p95 quando fizer benchmarks. Não alegue ganho sem medição. Evite alocações e consultas ECS desnecessárias por frame; não sacrifique clareza sem evidência.

Execute, quando aplicável e disponível:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build
```

Para formatar alterações próprias, use `cargo fmt --all` verificando o diff para não modificar trabalho alheio. Valide builds Windows/Linux em CI quando configurada; não alegue validação em plataforma não testada.

Testes de regressão devem cobrir timers, pulo, dash, colisão, troca bloqueada, quinas, inputs simultâneos, perda de foco, respawn, coleta de pistas, hipóteses e saves conforme o módulo alterado. Testes de simulação devem usar ticks controlados e tolerância numérica apropriada. Playtest manual é indispensável para game feel.

## 9. Fluxo de trabalho dos agentes

1. Inspecione requisitos, código e estado do repositório; identifique o marco atual.
2. Defina critérios de aceitação e plano curto. Para tarefas simples, implemente diretamente; para mudanças arquiteturais, dependências ou escopo, peça aprovação.
3. Faça alterações pequenas e coesas. Não refatore módulos não relacionados nem sobrescreva alterações existentes.
4. Adicione ou atualize testes relevantes; execute validações e revise o diff.
5. Registre decisões arquiteturais relevantes em `docs/adr/` com contexto, alternativas, decisão, consequências e status. Atualize GDD/TDD apenas quando autorizado.
6. Entregue resumo, arquivos alterados, comandos executados e resultados reais, limitações, riscos e próximos passos. Diferencie teste automatizado de validação manual.

Codex pode implementar; Gemini pode revisar. Ambos seguem as mesmas regras. Se Gemini for usado via CLI, um `GEMINI.md` pode apontar para este arquivo e exigir sua leitura. Não mantenha regras divergentes em dois documentos. Não suponha que outro agente tenha executado testes ou revisões.

Não faça commit, push, merge, publicação, exclusão de arquivos do usuário, reset destrutivo ou alterações de sistema sem autorização. Não exponha segredos, tokens ou dados privados. Não desative testes ou lints apenas para obter resultado verde.

## 10. Roadmap e controle de escopo

| Marco | Entrega | Critério de saída |
|---|---|---|
| M0 | Repositório, toolchain, janela, CI | Build e validações básicas funcionando |
| M1 | Sala cinza, corrida, pulo, colisão, dash | Movimento testável em timestep fixo |
| M2 | Wall jump, buffers, checkpoint, Echo Shift | Nenhuma troca aceita deixa jogador dentro de sólido |
| M3 | Pistas, diário, hipótese, desbloqueio | Dedução desbloqueia rota e progresso persiste |
| M4 | Estação, cinco salas, narrativa, arte e áudio | Vertical slice completo de 10–15 minutos, sem bloqueios |
| M5 | Playtests, profiling e correções | Decisão fundamentada sobre ampliação da produção |

Comece pelo primeiro marco não concluído, sem presumir progresso. Echo Anchor, Echo Replay e Echo Contradiction ficam fora do primeiro protótipo. Campanha de 3–5 horas é aspiracional, não compromisso. Não antecipe sistemas de produção sem necessidade.

## 11. Aprendizado do desenvolvedor

Explique brevemente decisões não triviais de ownership, borrowing, lifetimes, alocação, ECS, física e desempenho. Mostre alternativas quando houver trade-offs reais. Não esconda complexidade atrás de código gerado. Prefira soluções que o desenvolvedor possa compreender, manter e depurar.

## 12. Definição de pronto

Uma tarefa está pronta quando atende aos critérios acordados, respeita GDD/TDD, possui testes pertinentes, passa nas verificações disponíveis e não introduz regressões conhecidas. Pendências de ambiente, testes não executados e playtests necessários devem ser declarados. Não marque um marco como concluído sem evidência e validação humana quando necessária.
