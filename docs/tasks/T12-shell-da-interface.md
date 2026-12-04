# T12: shell da interface

Escopo: a base visual e estrutural do app. Sem telas de conteúdo (essas vêm na T13 e T14).

## O que fazer

Dentro do shell escolhido na T01 (veja o ADR):

- Layout geral, navegação e roteamento.
- **Tema claro e escuro** com tokens de design (cores, tipografia, espaçamento) definidos em um lugar só.
- **Navegação por teclado** e foco visível; atalho para a busca.
- **i18n** pt-BR e inglês desde já, preservando nomenclatura científica padrão.
- **Componentes base**: tabela densa, selo de origem do dado (experimental, computacional, etc.), célula de valor com qualificador, **célula de dado ausente visualmente distinta de zero**, link de fonte.
- Uma página de catálogo dos componentes (rota de desenvolvimento) para conferir estados e temas.

Siga a seção de interface do AGENTS.md: aparência de ferramenta científica, boa densidade de informação, sem cara de template genérico de IA.

## Pronto quando

- O app abre, troca de tema e de idioma, e navega por teclado.
- A página de catálogo mostra os componentes nos dois temas.
- Há teste dos componentes críticos (célula de valor com qualificador, célula de ausente) (mostre a saída).
- Você olhou a interface rodando de verdade (screenshot ou inspeção), não só compilou.
- `docs/STATUS.md` atualizado.

Ao terminar: atualize `docs/STATUS.md`, pare e entregue o relatório no formato do AGENTS.md.
