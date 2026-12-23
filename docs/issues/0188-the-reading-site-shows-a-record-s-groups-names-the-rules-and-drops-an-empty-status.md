---
type: Issue
title: The reading site shows a record's groups, names the rules and drops an empty status
description: Heading levels survive in the generated site, the domain type is named for its rules and terms, and a record without a status shows none.
status: closed
timestamp: 2026-12-23T11:55:34Z
---

## 0188. The reading site shows a record's groups, names the rules and drops an empty status

The reading site that `living-docs manage html` writes ([ADR 0115](../adr/0115-manage-html-renders-a-committed-multi-page-reading-site-into-docs-html-refreshed-by-the-pre-commit-hook.md)) is where a person reads the rules in force. Generated on 0.40.0 from a bundle with 12 domain records, one of them with its rules in groups, it hides the structure of a record in three places:

- **Every heading looks the same.** `below_title` in `living-docs-core/src/html/markdown.rs` moves a body heading four levels down and stops at `h6`, so `##` and `###` both become `h6`. A group title cannot be told from a rule title. In that site all 500 body headings of the ADR, issue, domain and constitution pages were `h6`.
- **The menu calls the rules a glossary.** `living-docs-core/src/html/site/strings.rs` names the domain type "Domain glossary" ("Glossário do domínio"), and a domain record holds rules as well as terms.
- **A record without a status shows an empty one.** The side panel of a domain record prints `Status` with nothing beside it, and the overview adds a column with no name for those records.

### Scope

In: the three points above, in the site's existing look, in both locales and both themes.

- Body headings keep their order of size below the record's title, whether the body starts at `##` (ADR, domain) or at `###` (issue). The stylesheet covers the levels the change brings into use.
- The domain type reads "Rules and terms" in English and "Regras e termos" in Brazilian Portuguese.
- A record whose type has no status shows no `Status` line. The overview has no unnamed column, and the record still counts in its type's total.

Out: a new visual design, a drawing of the described screen, a filter for rules, and any change to the markdown records or to `check`.

### Acceptance

- A1: a domain record with two `##` groups of `###` rules renders the group titles one level above the rule titles, and the two look different in the light and the dark theme. Proof: `a_group_of_rules_sits_one_level_above_its_rules` in `living-docs-core/src/html/site/tests/outline.rs`; both themes looked at in a site generated from 12 domain records.
- A2: an ADR with a `###` under a `##` and an issue with a `####` under a `###` keep the same difference, and no body heading is at or above the level of the record's title. Proof: `a_body_that_starts_at_a_deeper_level_keeps_the_same_outline` and `a_body_whose_only_headings_are_first_level_sits_below_the_title`, same file.
- A3: headings deeper than the site can show stop at `h6` and lose no text. Proof: `a_heading_deeper_than_the_page_can_show_stops_at_the_last_level_with_its_text`, same file.
- A4: the menu, the overview and the page title carry the new name in each locale. Proof: `the_domain_page_is_named_for_its_rules_and_terms_in_each_locale`, same file.
- A5: a record without a status has no `Status` line, and the overview has no column without a name; a record of a type with statuses renders as before. Proof: `a_record_without_a_status_shows_no_status_fact_and_one_with_it_does`, `the_overview_names_every_column_and_still_counts_a_record_without_a_status` and `a_blank_status_counts_as_no_status`, same file.
- A6: links from other records to a record, and a second run with no change in the bundle, work as before: no broken link and no file rewritten. Proof: the generated site had 350 links and none broken, and a second run gave the same files; `cargo test -p living-docs --test manage_html --test manage_html_manifest`.
