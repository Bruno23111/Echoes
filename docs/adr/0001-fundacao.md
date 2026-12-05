# ADR 0001 — Fundação desktop

**Status** — Decisão aprovada. Integração e validação em Windows e Linux pendentes.

## Contexto

O M0 precisa exercitar o caminho de inicialização de um jogo desktop em Windows e Linux. GDD e TDD definem Rust e Bevy como base e preveem apresentação 2D. A versão de Rust precisa ser estável e reproduzível entre estações de trabalho e CI.

## Alternativas

- Usar o perfil `2d` do Bevy simplificaria o manifesto, mas também ativaria suporte a controles, cenas e seleção de entidades por ponteiro.
- Usar um canal `stable` móvel permitiria receber atualizações de Rust automaticamente, com risco de diferenças de compilador e lints entre máquinas.

## Decisão

- Fixar Rust 1.100.0 com edição 2024, Rustfmt e Clippy. O manifesto do Bevy 0.20.1 declara Rust mínimo de 1.97.1. A engine usa licença MIT ou Apache-2.0. [Manifesto do Bevy 0.20.1](https://github.com/bevyengine/bevy/blob/v0.20.1/Cargo.toml)
- Fixar Bevy 0.20.1 como dependência direta, habilitando explicitamente a base da aplicação, a integração de janela nativa e o renderizador 2D. No Linux, habilitar Wayland e X11.
- Criar uma janela inicial de 960×540, equivalente a três vezes as dimensões da resolução virtual prevista de 320×180. A dimensão inicial é uma escolha de teste do M0. A implementação de resolução virtual e escala inteira pertence à etapa em que houver conteúdo para validar. A configuração de amostragem de imagens já usa `nearest`.
- Separar a composição em `main.rs` da configuração de apresentação. O plugin recebe um empréstimo mutável de `App` durante a configuração. Em `Startup`, o sistema usa `Commands` para enfileirar a criação da entidade com `Camera2d`. Um teste roda a mesma configuração de câmera sem abrir uma janela, atualizando a aplicação duas vezes para detectar a criação repetida.
- Executar formatação, Clippy, testes e build no GitHub Actions para Windows e Linux. Usar `--locked` nas operações que resolvem dependências e versionar o lockfile gerado pelo Cargo.

## Consequências

O recorte de features reduz o que é compilado e requer revisar o manifesto quando novos recursos entrarem no escopo. Atualizações de Rust ou Bevy exigem atualizar as versões fixadas, revalidar a CI e revisar mudanças de API e licenças transitivas. O teste da câmera cobre o agendamento no ECS. O teste manual cobre a integração com a janela e o driver gráfico.
