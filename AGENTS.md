# AGENTS.md — openPharma

Regras permanentes do projeto. Valem para qualquer tarefa neste repositório.
Código e identificadores em inglês. Documentação em português do Brasil, com versão em inglês quando fizer sentido.

## O que é o projeto

openPharma é uma plataforma open-source para explorar farmacologia da molécula ao efeito: propriedades físico-químicas, alvos moleculares, afinidades, farmacocinética, interações e literatura, sempre com rastreabilidade até a fonte.

Público: estudantes, pesquisadores, profissionais de saúde e curiosos de farmacologia molecular.
É uma ferramenta científica e educacional. Não substitui avaliação clínica individualizada e nunca deve sugerir ajuste de dose.

Não é um catálogo de bulas. O diferencial é: dado quantitativo real, com contexto experimental, e conflitos entre estudos visíveis.

Formato: **aplicativo desktop** (Linux e Windows), com dados locais e uso da GPU para visualização molecular. Um site pode vir depois, reaproveitando o núcleo, mas não projete nem implemente para ele agora.

## Como trabalhar

- Você tem autonomia para decisões técnicas triviais. Não peça aprovação para cada uma.
- Pare e pergunte apenas quando: a licença de uma fonte for incerta e isso bloquear uma importação, uma decisão for cara ou irreversível, uma mudança de stack for necessária, ou este arquivo conflitar com o pedido.
- Questione decisões ruins, inclusive minhas, com justificativa técnica ou científica.
- Implemente e verifique. Plano sem código não é entrega. Código sem teste rodado também não.
- Investigue a causa raiz antes de aplicar remendo.
- Não escreva código só para aumentar volume. Qualidade, consistência e manutenção vêm primeiro.
- Nunca declare algo concluído sem evidência de que funciona (teste executado, saída real, tela verificada).
- Se algo não foi testado, diga isso explicitamente no relatório.
- Ao terminar cada tarefa, atualize `docs/STATUS.md` (no máximo ~20 linhas): o que existe, como rodar, o que falta, decisões em aberto. É a passagem de bastão entre sessões. Cada tarefa roda em sessão nova, então esse arquivo é a memória do projeto.
- Faça só o escopo da tarefa pedida. Se achar algo valioso fora do escopo, anote em `docs/STATUS.md` em vez de implementar.
- O plano do projeto fica em `docs/PLANO.md` (índice) e `docs/tasks/` (uma tarefa por arquivo). Leia o índice e apenas os arquivos das tarefas pedidas na sessão. Não leia nem implemente tarefas futuras.

### Relatório ao final de cada bloco de trabalho

1. O que foi implementado.
2. O que foi efetivamente testado (e como).
3. Decisões tomadas e por quê.
4. Limitações que permanecem.
5. Problemas científicos ou técnicos encontrados.
6. Próximos passos mais úteis.

## Integridade científica (inegociável)

- IA ajuda a escrever o software. IA nunca é fonte de dado científico.
- Nunca invente valor, artigo, autor, DOI, PMID ou resultado. Lacuna fica como lacuna.
- Dado ausente é mostrado como ausente. Nunca como zero. Ausência de evidência não é evidência de ausência.
- Resultados conflitantes coexistem no banco. Não resolva divergência por média ou por descarte.
- Não calcule "afinidade média universal" entre estudos que não são metodologicamente comparáveis.
- Não deduza eficácia clínica, potência sedativa ou superioridade terapêutica a partir de afinidade por um único receptor.
- Não apresente docking, modelo ou predição como resultado experimental. A origem do dado sempre aparece: experimental, clínico, in vitro, in vivo, computacional, predito, regulatório, hipótese, calculado pela aplicação.
- Não declare combinação medicamentosa "segura" por ausência de interação registrada.
- Alertas e classificações de gravidade só com metodologia e fonte explícitas.
- Relações no grafo têm tipo semântico, direção quando aplicável e referência. Correlação não vira causalidade.
- Não contorne paywalls.

## Modelo de dados

Todo dado quantitativo guarda, sempre que existir na fonte:

- valor original, unidade original e qualificador (`<`, `>`, `~`, `=`, intervalo);
- métrica (Ki, Kd, IC50, EC50, Emax, etc.). Elas não são equivalentes e não são fundidas;
- tipo de ensaio (ligação, funcional), espécie, tecido, condições experimentais, método de detecção;
- fonte, ID no registro de origem, versão/data do snapshot, DOI/PMID;
- histórico de importação e transformação.

Regras:

- Valor normalizado (ex.: pKi) é derivado, nunca substitui o original. Conversões precisam ser dimensionalmente válidas e documentadas.
- Várias observações para o mesmo par composto-alvo são esperadas. Deduplicar não pode perder evidência independente.
- Não unifique automaticamente sais, enantiômeros, racematos, pró-fármacos e metabólitos. Modele essas relações explicitamente.
- Mantenha dado bruto de origem separado do normalizado, quando a licença permitir.
- Trate arquivos importados e respostas de API como conteúdo não confiável. Valide tudo.
- Dados sintéticos só em fixtures de teste, claramente identificados e isolados. Nunca em produção ou em demonstração.

## Fontes e licenças

Candidatas: ChEMBL, BindingDB, PubChem, IUPHAR/BPS Guide to Pharmacology, UniProt, RCSB PDB, PubMed, Europe PMC, Reactome, Open Targets, DailyMed, openFDA, ANVISA, EMA.

- Antes de importar qualquer fonte, registre em `docs/sources/<fonte>.md`: licença, redistribuição, atribuição, acesso em massa, limites de API, versionamento, identificadores, formato.
- Acesso público não significa redistribuição livre. Na dúvida, não redistribua e sinalize.
- Prefira snapshots versionados e importações reproduzíveis a consultas externas a cada requisição do usuário.

## Stack (preferência inicial, não dogma)

- Núcleo e pipeline de dados: Rust (Tokio, Serde, SQLx ou equivalente), em crates separados da camada de UI, para que um futuro site ou CLI reaproveitem o mesmo núcleo.
- Shell do app: Tauri é a preferência inicial (combina com o núcleo em Rust). Electron é a alternativa se o WebView do Tauri der problema de WebGL ou desempenho no Linux ou no Windows. Decida por teste medido (ADR), não por gosto.
- Banco: local e embutido, sem exigir que o usuário instale um servidor. SQLite é o ponto de partida. PostgreSQL embutido só se um requisito concreto (ex.: cartucho RDKit) justificar o custo de distribuição. Sem banco de grafos.
- Frontend: TypeScript + SvelteKit dentro do shell do app.
- Química: RDKit.js (WebAssembly) como escolha inicial para desenhar estruturas, parsear SMILES e calcular descritores dentro do próprio app. Só considere sidecar nativo ou Python se um requisito concreto (ex.: busca por subestrutura em larga escala) não couber em WASM. Mol* para visualização molecular. Cytoscape.js (ou equivalente) para grafos.
- Python permitido em processamento científico quando for a melhor ferramenta. C/C++ só em componentes específicos que se beneficiem.
- Monólito modular. Sem microserviços, Kubernetes ou infraestrutura distribuída sem necessidade demonstrada.
- Deve rodar em Linux e Windows, e em máquina modesta.
- Instalação sem fricção: o usuário final não instala servidor de banco nem toolchain.
- Se encontrar alternativa melhor, proponha com prós, contras e custo de manutenção.

## Interface

- Aparência de ferramenta científica: densidade de informação boa, tipografia legível, hierarquia clara, modo claro e escuro, teclado, acessibilidade.
- Evite: cards gigantes, gradientes gratuitos, glassmorphism, ícone decorativo, animação sem função, cara de template genérico de IA.
- Visualização molecular e grafos aproveitam aceleração por GPU (WebGL/WebGPU). Meça em GPU dedicada e integrada e tenha um fallback decente.
- Estrutura preparada para pt-BR e inglês desde o início, preservando nomenclatura científica padrão.
- Busca determinística. IA generativa não substitui mecanismo de busca.

## Qualidade e segurança

- Testes para: conversão de unidades, normalização, importação, reconciliação de entidades, integridade referencial, proveniência, parsing de estruturas, consultas e APIs. Use testes de propriedade onde fizer sentido.
- Segredos nunca no repositório. Sem telemetria invasiva. Sem autenticação obrigatória onde não for necessária.
- Documentação só do que existe. Não infle docs.
- Decisões arquiteturais relevantes viram ADR curto em `docs/adr/`.
- Mantenha atualizados: `docs/architecture.md`, `docs/data-model.md`, `docs/sources/`, `docs/limitations.md` e o setup de desenvolvimento no README.

## Convenções do repositório

(Preencher conforme o projeto tomar forma: estrutura de pastas, comandos de build/test/lint, estilo de código.)
