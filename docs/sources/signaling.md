# Signaling pathway sources

Research snapshot reviewed 2026-12-04. This review supports a small human GPCR signaling slice and does not authorize a full bulk import.

## IUPHAR/BPS Guide to PHARMACOLOGY

- **Content:** curated target-level primary and secondary GPCR transduction mechanisms; target-specific notes, species, and numbered literature references. The human HRH1 page identifies Gq/G11 coupling and PLC/Ca2+ mobilization; its histamine-family introduction distinguishes H1, H2, H3, and H4 routes. The 5-HT2A page records primary Gq/G11 to PLC and secondary Gi/o to adenylyl-cyclase inhibition, with functional assay context that must not be generalized across systems.
- **License:** database under ODbL; database contents under CC BY-SA 4.0. Reuse needs attribution and derivatives of the content must retain CC BY-SA 4.0. Keep those data files and their attribution distinct from software licensing; the project's overall data/software licensing still needs a release decision.
- **Access:** public target pages and target detail HTML are accessible. The documented REST endpoint `targets/{targetId}/transduction` is available for repeatable retrieval, but an unauthenticated request on 2026-12-04 returned “API key is missing”; bulk/API imports are blocked until a key is obtained. Do not scrape around that access control. Use the public pages for this tiny manually curated source slice and preserve exact page URLs, target IDs, reference numbers/PMIDs, species, and available assay context. Recheck the license and access terms before expanding beyond the reviewed slice.
- **Versioning:** cite the Guide release/snapshot date and the reviewed date; the HTML pages expose target IDs and revision status but the public page checked here did not expose a stable snapshot release in the response. No API snapshot is claimed.
- **Attribution:** “IUPHAR/BPS Guide to PHARMACOLOGY”; link each target/family page and cite the listed literature. Database citation guidance: <https://www.guidetopharmacology.org/about.jsp>.

## Reactome

- **Content:** human pathway hierarchy and mechanistic events. The reviewed pathways include G alpha (q) signalling events (R-HSA-416476), PLC beta mediated events (R-HSA-112043), and PLC-beta hydrolysis of PIP2 to DAG and IP3 (R-HSA-114688). Reactome provides a general human Gq/PLC mechanism; it does not establish a target-specific H1-to-every-downstream-event link by itself. Only connect downstream steps after a receptor-specific source establishes the receptor's coupling.
- **License:** Reactome database data and data derived from it are CC0 1.0. Do not redistribute Reactome diagrams, artwork, icons, or branding as data; those are CC BY 4.0 and require attribution plus marking modifications. Software is Apache 2.0 except stated third-party dependencies. This initial slice stores textual event identifiers and labels, not artwork or software.
- **Access and format:** public Content Service API and release downloads are available. Supported exports include BioPAX, SBML, PSI-MITAB, and SBGN. Use versioned releases for reproducible imports; the reviewed Content Service pathway pages were reachable without authentication. Preserve Reactome stable IDs, release date/version, human species, event URL, and reference IDs.
- **Attribution:** link the corresponding Reactome event and include the Reactome project citation on imported datasets. License: <https://reactome.org/license>.

## Scope and import policy

The first slice is a clearly attributed H1/Gq/PLC educational pathway. GtoPdb establishes histamine as an endogenous ligand for histamine receptors and the H1 receptor's primary Gq/G11-to-PLC/Ca2+ coupling; Reactome supplies generic human downstream reaction detail for PIP2, IP3, DAG, intracellular calcium, and PKC. This is a curated juxtaposition of independently sourced steps, not a claim that Reactome annotates each event specifically to H1 or that every tissue/ligand context behaves identically. Tissue, ligand bias, and cell assay context are left unspecified unless a source supplies them. Missing context is represented as missing.

For the initial bundled data, store only necessary factual labels, stable source identifiers, source URLs, source/evidence type, species, context, reference identifiers, and import history. Keep an attribution record alongside every snapshot. Do not copy source diagrams or infer Gs/Gi/Gq routes for targets by receptor family alone.

## Reviewed references

- GtoPdb Histamine receptors introduction: <https://www.guidetopharmacology.org/GRAC/FamilyIntroductionForward?familyId=33>.
- GtoPdb H1 receptor, target 262: <https://www.guidetopharmacology.org/GRAC/ObjectDisplayForward?objectId=262>.
- GtoPdb 5-HT2A receptor, target 6 (secondary context reference): <https://www.guidetopharmacology.org/GRAC/ObjectDisplayForward?familyId=1&familyType=GPCR&objectId=6>.
- GtoPdb web services and API access: <https://www.guidetopharmacology.org/webServices.jsp>.
- Reactome G alpha (q) signalling events, R-HSA-416476: <https://reactome.org/content/detail/R-HSA-416476>.
- Reactome PLC beta mediated events, R-HSA-112043: <https://reactome.org/content/detail/R-HSA-112043>.
- Reactome PLC-beta hydrolyses PIP2 to DAG and IP3, R-HSA-114688: <https://reactome.org/content/detail/R-HSA-114688>.
