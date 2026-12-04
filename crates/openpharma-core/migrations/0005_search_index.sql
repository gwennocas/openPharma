CREATE TABLE search_documents (
    id INTEGER PRIMARY KEY,
    entity_type TEXT NOT NULL CHECK (entity_type IN ('compound','target')),
    entity_id TEXT NOT NULL,
    display_name TEXT NOT NULL,
    field TEXT NOT NULL,
    value TEXT NOT NULL,
    UNIQUE (entity_type, entity_id, field, value)
) STRICT;
CREATE INDEX search_documents_entity_idx ON search_documents(entity_type,entity_id);
CREATE VIRTUAL TABLE search_fts USING fts5(value,content='search_documents',content_rowid='id',tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER search_documents_ai AFTER INSERT ON search_documents BEGIN INSERT INTO search_fts(rowid,value) VALUES(new.id,new.value); END;
CREATE TRIGGER search_documents_ad AFTER DELETE ON search_documents BEGIN INSERT INTO search_fts(search_fts,rowid,value) VALUES('delete',old.id,old.value); END;
CREATE TRIGGER search_documents_au AFTER UPDATE ON search_documents BEGIN INSERT INTO search_fts(search_fts,rowid,value) VALUES('delete',old.id,old.value); INSERT INTO search_fts(rowid,value) VALUES(new.id,new.value); END;

INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'compound',id,COALESCE(preferred_name,id),'preferredName',preferred_name FROM compounds WHERE preferred_name IS NOT NULL;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'compound',c.id,COALESCE(c.preferred_name,c.id),'synonym',s.synonym FROM compound_synonyms s JOIN compounds c ON c.id=s.compound_id;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'compound',c.id,COALESCE(c.preferred_name,c.id),'identifier',i.identifier FROM compound_identifiers i JOIN compounds c ON c.id=i.compound_id;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'target',id,COALESCE(preferred_name,id),'preferredName',preferred_name FROM targets WHERE preferred_name IS NOT NULL;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'synonym',s.synonym FROM target_synonyms s JOIN targets t ON t.id=s.target_id;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'identifier',i.identifier FROM target_identifiers i JOIN targets t ON t.id=i.target_id;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneSymbol',g.symbol FROM target_genes tg JOIN targets t ON t.id=tg.target_id JOIN genes g ON g.id=tg.gene_id WHERE g.symbol IS NOT NULL;
INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value)
SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneIdentifier',gi.identifier FROM target_genes tg JOIN targets t ON t.id=tg.target_id JOIN gene_identifiers gi ON gi.gene_id=tg.gene_id;

CREATE TRIGGER search_compounds_ai AFTER INSERT ON compounds WHEN new.preferred_name IS NOT NULL BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) VALUES('compound',new.id,COALESCE(new.preferred_name,new.id),'preferredName',new.preferred_name);
END;
CREATE TRIGGER search_compounds_au AFTER UPDATE OF preferred_name ON compounds BEGIN
    DELETE FROM search_documents WHERE entity_type='compound' AND entity_id=new.id AND field='preferredName';
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'compound',new.id,COALESCE(new.preferred_name,new.id),'preferredName',new.preferred_name WHERE new.preferred_name IS NOT NULL;
END;
CREATE TRIGGER search_compounds_ad AFTER DELETE ON compounds BEGIN DELETE FROM search_documents WHERE entity_type='compound' AND entity_id=old.id; END;

CREATE TRIGGER search_compound_synonyms_ai AFTER INSERT ON compound_synonyms BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'compound',c.id,COALESCE(c.preferred_name,c.id),'synonym',new.synonym FROM compounds c WHERE c.id=new.compound_id;
END;
CREATE TRIGGER search_compound_synonyms_ad AFTER DELETE ON compound_synonyms BEGIN DELETE FROM search_documents WHERE entity_type='compound' AND entity_id=old.compound_id AND field='synonym' AND value=old.synonym; END;
CREATE TRIGGER search_compound_identifiers_ai AFTER INSERT ON compound_identifiers BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'compound',c.id,COALESCE(c.preferred_name,c.id),'identifier',new.identifier FROM compounds c WHERE c.id=new.compound_id;
END;
CREATE TRIGGER search_compound_identifiers_ad AFTER DELETE ON compound_identifiers BEGIN DELETE FROM search_documents WHERE entity_type='compound' AND entity_id=old.compound_id AND field='identifier' AND value=old.identifier; END;

CREATE TRIGGER search_targets_ai AFTER INSERT ON targets WHEN new.preferred_name IS NOT NULL BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) VALUES('target',new.id,COALESCE(new.preferred_name,new.id),'preferredName',new.preferred_name);
END;
CREATE TRIGGER search_targets_au AFTER UPDATE OF preferred_name ON targets BEGIN
    DELETE FROM search_documents WHERE entity_type='target' AND entity_id=new.id AND field='preferredName';
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',new.id,COALESCE(new.preferred_name,new.id),'preferredName',new.preferred_name WHERE new.preferred_name IS NOT NULL;
END;
CREATE TRIGGER search_targets_ad AFTER DELETE ON targets BEGIN DELETE FROM search_documents WHERE entity_type='target' AND entity_id=old.id; END;
CREATE TRIGGER search_target_synonyms_ai AFTER INSERT ON target_synonyms BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'synonym',new.synonym FROM targets t WHERE t.id=new.target_id;
END;
CREATE TRIGGER search_target_synonyms_ad AFTER DELETE ON target_synonyms BEGIN DELETE FROM search_documents WHERE entity_type='target' AND entity_id=old.target_id AND field='synonym' AND value=old.synonym; END;
CREATE TRIGGER search_target_identifiers_ai AFTER INSERT ON target_identifiers BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'identifier',new.identifier FROM targets t WHERE t.id=new.target_id;
END;
CREATE TRIGGER search_target_identifiers_ad AFTER DELETE ON target_identifiers BEGIN DELETE FROM search_documents WHERE entity_type='target' AND entity_id=old.target_id AND field='identifier' AND value=old.identifier; END;

CREATE TRIGGER search_genes_ai AFTER INSERT ON genes WHEN new.symbol IS NOT NULL BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneSymbol',new.symbol FROM target_genes tg JOIN targets t ON t.id=tg.target_id WHERE tg.gene_id=new.id;
END;
CREATE TRIGGER search_genes_au AFTER UPDATE OF symbol ON genes BEGIN
    DELETE FROM search_documents WHERE entity_type='target' AND field='geneSymbol' AND entity_id IN (SELECT target_id FROM target_genes WHERE gene_id=new.id);
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneSymbol',new.symbol FROM target_genes tg JOIN targets t ON t.id=tg.target_id WHERE tg.gene_id=new.id AND new.symbol IS NOT NULL;
END;
CREATE TRIGGER search_gene_identifiers_ai AFTER INSERT ON gene_identifiers BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneIdentifier',new.identifier FROM target_genes tg JOIN targets t ON t.id=tg.target_id WHERE tg.gene_id=new.gene_id;
END;
CREATE TRIGGER search_gene_identifiers_ad AFTER DELETE ON gene_identifiers BEGIN
    DELETE FROM search_documents WHERE entity_type='target' AND field='geneIdentifier' AND value=old.identifier AND entity_id IN (SELECT target_id FROM target_genes WHERE gene_id=old.gene_id);
END;
CREATE TRIGGER search_target_genes_ai AFTER INSERT ON target_genes BEGIN
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneSymbol',g.symbol FROM targets t JOIN genes g ON g.id=new.gene_id WHERE t.id=new.target_id AND g.symbol IS NOT NULL;
    INSERT OR IGNORE INTO search_documents(entity_type,entity_id,display_name,field,value) SELECT 'target',t.id,COALESCE(t.preferred_name,t.id),'geneIdentifier',gi.identifier FROM targets t JOIN gene_identifiers gi ON gi.gene_id=new.gene_id WHERE t.id=new.target_id;
END;
CREATE TRIGGER search_target_genes_ad AFTER DELETE ON target_genes BEGIN
    DELETE FROM search_documents WHERE entity_type='target' AND entity_id=old.target_id AND field IN ('geneSymbol','geneIdentifier') AND value IN (SELECT symbol FROM genes WHERE id=old.gene_id UNION SELECT identifier FROM gene_identifiers WHERE gene_id=old.gene_id);
END;

INSERT INTO search_fts(search_fts) VALUES('rebuild');
