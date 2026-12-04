# T27: auditoria científica final e documentação

Escopo: revisar o que existe. Não adicione funcionalidades.

## O que fazer

1. **Auditoria por amostragem**: sorteie pelo menos 30 observações (de fontes e alvos variados), compare cada uma com o registro original na fonte (valor, unidade, qualificador, métrica, ensaio, espécie, referência) e registre o resultado em `docs/audit-YYYY-MM.md`. Qualquer divergência vira correção no importador com teste de regressão.
2. **Varredura de regras inegociáveis** (com testes onde der): nenhum lugar da interface mostra ausente como zero, média universal, "seguro", "mais potente/melhor", dado computacional sem rótulo, ou valor sem fonte.
3. **Texto da interface**: revise todos os textos que afirmam algo científico; cada afirmação tem fonte ou foi removida.
4. **Documentação**: README (o que é, como instalar, como rodar, como contribuir), `docs/architecture.md`, `docs/data-model.md`, `docs/limitations.md` (o que o openPharma não faz e onde os dados são fracos), `docs/sources/` atualizado e licenças conferidas.
5. **Aviso educacional** visível no app (ferramenta científica e educacional, não substitui avaliação clínica).
6. Liste o que ficou de fora e as ideias futuras do `docs/PLANO.md` que fazem mais sentido a seguir.

## Pronto quando

- O relatório de auditoria existe, com divergências corrigidas ou justificadas.
- Os testes de varredura passam (mostre a saída).
- A documentação bate com o que existe de verdade, sem inflar.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
