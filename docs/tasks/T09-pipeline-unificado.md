# T09: comando único de importação e relatório de qualidade

Escopo: orquestrar o que já existe. Sem novas fontes, sem telas.

## O que fazer

- Um comando único que, a partir de banco vazio, baixa (ou lê de cache) os snapshots, roda T05 a T08 na ordem certa e gera o banco final.
- Um **manifesto de snapshot** (`data-manifest.json`): fonte, versão, data, hash do arquivo, contagens.
- **Relatório de qualidade** gerado: observações por fonte, por métrica e por alvo; campos ausentes por fonte; registros rejeitados e motivos; observações marcadas como duvidosas; possíveis duplicatas entre fontes.
- Falha de uma etapa não deixa o banco pela metade: a importação é transacional ou recomeçável.
- `docs/import.md` explicando como rodar, como atualizar um snapshot e como reproduzir um banco a partir do manifesto.

## Pronto quando

- O comando único roda do zero e termina com o relatório de qualidade.
- Rodar de novo produz o mesmo banco (mostre contagens iguais e hashes do manifesto).
- Um teste de integração cobre uma falha no meio da importação.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
