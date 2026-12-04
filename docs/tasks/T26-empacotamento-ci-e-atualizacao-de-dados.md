# T26: empacotamento, CI e atualização de dados

Escopo: distribuir o app e manter os dados atualizáveis.

## O que fazer

1. **Empacotamento** para Linux (AppImage e/ou pacote nativo) e Windows (instalador), conforme o shell escolhido. Instalação sem exigir servidor de banco nem toolchain.
2. **CI** (GitHub Actions ou equivalente): build, testes (Rust, TypeScript, importadores com fixtures), lint e verificação de migrations nos dois sistemas.
3. **Pacote de dados versionado**: o banco final distribuído como arquivo versionado, com o manifesto da T09, e mecanismo no app para verificar e instalar uma versão nova. Respeite a redistribuição permitida por cada licença: se uma fonte não puder ser redistribuída, o app deve conseguir montar o banco localmente a partir da fonte.
4. **Tela de créditos e licenças**: atribuição exigida de cada fonte, versão dos dados, licenças das dependências.
5. Verificação de integridade (hash) ao instalar dados.

## Pronto quando

- O CI passa em um commit limpo e produz instaladores.
- Instalo em uma máquina limpa (ou VM), abro o app e busco "quetiapina".
- Atualizo o pacote de dados para uma versão de teste e o app mostra a versão nova.
- A tela de créditos lista todas as fontes com a atribuição exigida.
- `docs/STATUS.md` atualizado. Diga no relatório o que você não conseguiu testar (ex.: o outro sistema operacional).

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
