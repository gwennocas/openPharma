# T17: estruturas 2D e 3D

Escopo: estruturas de fármacos e de proteínas, sem complexos e sítios (T18).

## O que fazer

- Estrutura 2D do fármaco (RDKit.js), com estereoquímica visível.
- Estrutura 3D de proteína no Mol*, a partir do RCSB PDB, para os alvos do subconjunto que tenham estrutura experimental.
- **Metadados do PDB** guardados no banco (ID, método, resolução, ano, organismo, ligantes presentes), obtidos de forma reproduzível e respeitando a licença do PDB (registre em `docs/sources/rcsb-pdb.md`).
- **Diferenciar sempre a natureza da estrutura**: experimental (com método e resolução), predita (ex.: AlphaFold, se usada) ou conformação gerada computacionalmente. O selo aparece junto da estrutura.
- Conformações 3D de fármaco geradas pelo RDKit aparecem rotuladas como geradas computacionalmente.
- Mostrar apenas estruturas que realmente correspondem ao alvo e à espécie indicados; se a espécie da estrutura difere da espécie de interesse, avisar.
- Desempenho: carregamento medido, e fallback decente se não houver GPU adequada.

## Pronto quando

- Página de fármaco mostra a 2D; página de alvo mostra a 3D com selo, método, resolução e espécie.
- Testes cobrem o parsing de metadados e o rótulo de natureza da estrutura (mostre a saída).
- Você conferiu a interface rodando.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
