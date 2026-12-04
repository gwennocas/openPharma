# T01: reconhecimento e spike do shell do app

Escopo: só isto. Não importe dados, não crie banco, não crie telas finais.

## O que fazer

1. **Reconhecimento.** Inspecione ambiente e repositório: sistema operacional, versões de Rust, Node, Python, o que já existe no repo. Liste o que falta instalar.
2. **Spike do shell.** Crie um Tauri mínimo com SvelteKit que abra o Mol* e carregue uma estrutura experimental real de proteína com ligante (um PDB do RCSB). Meça tempo de carregamento e fluidez ao girar e dar zoom. Se o Tauri der problema de WebGL ou desempenho, repita com um Electron mínimo e compare.
3. **Spike do RDKit.js.** No mesmo app, desenhe em 2D uma molécula a partir de um SMILES e calcule a massa molecular com RDKit.js (WebAssembly). Registre o tempo de carga do módulo WASM.
4. **Decisão.** ADR em `docs/adr/` com o shell escolhido, os números medidos e o que precisa ser verificado no outro sistema operacional.

## Pronto quando

- O app abre com um comando documentado e mostra a estrutura 3D e a molécula 2D.
- O ADR tem números reais, não impressões.
- `docs/STATUS.md` existe e está atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
