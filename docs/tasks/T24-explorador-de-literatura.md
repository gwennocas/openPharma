# T24: explorador de literatura

Escopo: localizar e navegar referências ligadas aos dados do banco.

## O que fazer

1. **Fontes**: `docs/sources/literatura.md` avaliando PubMed (E-utilities) e Europe PMC: licença de uso, limites de requisição, o que se pode guardar (metadados, resumo) e o que não.
2. **Base local de referências** a partir do que já está no banco (DOI e PMID das observações). Metadados e resumos só quando a licença permitir. Cache local, para a tela não depender de consulta externa a cada clique.
3. **Interface**: busca por PMID, DOI, fármaco, alvo e mecanismo; filtros por ano e por tipo de estudo (quando a fonte classifica); link para a publicação original; resumo quando permitido; **exportação** em BibTeX e RIS.
4. **Navegação ligada aos dados**: de uma referência para as observações do banco que vêm dela, e das observações para a referência.
5. Atualização de metadados opcional e explícita (o usuário decide quando buscar na rede), respeitando limites de API.

## Regras

- Não invente artigo, autor, DOI ou resultado. Referência sem metadado completo aparece incompleta.
- Não contorne paywall: o app só leva ao link oficial.

## Pronto quando

- Busco um PMID real do banco e vejo metadados, link original e as observações ligadas a ele; exporto em BibTeX.
- Testes de parsing, de exportação e de ausência de metadado (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
