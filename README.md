# gitx

Atalhos de Git para o terminal. Chama o `git` por baixo e mostra um resumo mais legível.

## Comandos

```sh
cargo install --path .        # ou: cargo build --release

gitx status        # branch e contagem de staged, modificados e não rastreados
gitx log 20        # últimos 20 commits, com autor e data relativa
gitx branches      # branches com a data do último commit; * marca a atual
gitx sync          # git fetch --prune e pull somente fast-forward
```

`gitx sync` nunca faz merge automaticamente. Se a branch divergiu do remoto, o git recusa e você decide o que fazer.

## Testes

```sh
cargo test
```

Os testes cobrem a leitura da saída do git, sem precisar de repositório.
