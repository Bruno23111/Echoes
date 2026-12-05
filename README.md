# Echoes

Jogo 2D em pré-produção. O M0 prepara a aplicação desktop, a janela inicial e as verificações para Windows e Linux.

## Executar

Use o Rustup para carregar o Rust, o Rustfmt e o Clippy definidos em `rust-toolchain.toml`. No Windows, a toolchain MSVC requer o linker e o SDK do Visual Studio Build Tools. No Ubuntu, o build requer `pkg-config`, `libwayland-dev` e `libxkbcommon-dev`. Em ambos os sistemas, a execução requer uma sessão gráfica e um driver compatível com o renderizador do Bevy.

Na primeira execução em um ambiente com acesso ao crates.io, gere o `Cargo.lock` com `cargo generate-lockfile`. Inclua o arquivo gerado no versionamento para que o desenvolvimento local e a CI usem as mesmas versões transitivas.

```sh
cargo run --locked
```

Para a validação manual, confirme que a janela intitulada **Echoes** abre com fundo escuro, responde ao redimensionamento e encerra o processo ao fechar.

## Verificações

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

A CI executa esses comandos em Windows e Linux. O teste da câmera roda iterando a aplicação ECS sem iniciar o renderizador ou abrir janela.

Os documentos de referência estão na raiz, em [GDD](Echoes_GDD_v0.1.docx) e [TDD](Echoes_TDD_v0.1.docx). A escolha da stack está no [ADR 0001](docs/adr/0001-fundacao.md).
