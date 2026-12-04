# T14: página de alvo e navegação entre fármacos e alvos

Escopo: página de alvo e a navegação bidirecional. Nada além disso.

## O que fazer

1. **Página de alvo**: nomenclatura padronizada, gene, IDs (UniProt, IUPHAR), família e subtipo, ligantes endógenos quando houver, e a lista de compostos com observações nesse alvo.
2. **Navegação bidirecional**: da página de fármaco para a de alvo e vice-versa, com histórico (voltar funciona) e links partindo de cada linha da tabela.
3. **Navegação por família de alvos** (ex.: receptores serotoninérgicos), se os dados importados permitirem; se não permitirem, registre a limitação.

## Pronto quando

- Navego de quetiapina para H1 e de H1 para outro composto, e volto.
- A página de alvo mostra os identificadores das duas fontes (T06).
- Os testes dos componentes críticos passam (mostre a saída) e você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

**Checkpoint:** com a T14 pronta existe o primeiro app utilizável. Use de verdade antes de seguir para a próxima fase.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
