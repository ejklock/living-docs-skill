---
type: Issue
title: Make the site's SVG scrub read markup the way an HTML parser does
description: The diagram SVG scrub ends tags and comments where an HTML parser does, decodes character references and drops the ping attribute, so no external reference survives even when the scrub is called directly.
status: closed
timestamp: 2026-11-28T19:33:39Z
---

## 0171. Make the site's SVG scrub read markup the way an HTML parser does

## Make the site's SVG scrub read markup the way an HTML parser does

The site renderer (issue 0164, `living-docs-core/src/html/site/svg.rs`) removes every external reference from a diagram's SVG before inlining it. The last review of that slice (2026-11-28) found that the scrub, called directly, reads markup differently from an HTML parser and returns these unchanged: a quote inside an attribute name that makes a tag swallow the next element (`<p x'><img src=https://…>'>`); a comment closed by `--!>`; `<!x '…'>`, `<?x '…'>` and `<![CDATA[…]]>` holding a tag; character references in CSS values (`u&#114;l(https://…)`); and the `ping` attribute. None reached the page through a real diagram: merman escaped or removed each form when sent as a label or a `style`, `classDef`, `linkStyle`, `themeCSS` or `click` directive, and the page policy allows no network scheme. This is defence in depth for a scrub that today only receives merman's output.

### Scope

In: `living-docs-core/src/html/site/svg.rs` and its tests. Out: the page policy; the renderer's own escaping.

### Decision

- Tracked separately from issue 0164 because that slice used its three review rounds and no caller reaches these forms (session, 2026-11-28). Not taken: a fourth round on the site slice.
- The scrub keeps its own walk over the markup, so a valid diagram keeps its bytes, and `htmlize` decodes the character references. An HTML tokenizer, `html5ever`, judges the result in the tests only. Both were already in the dependency tree through `merman`. Not taken: writing the page from what `html5ever` reads, which would rewrite every diagram.
- A browser reads `<style>`, `<title>` and CDATA one way in SVG and another in the HTML of a label. So the scrub drops comments, declarations and CDATA openings, and any attribute or style rule that holds a `<`. A drawn diagram has none of them.

### Acceptance

- A1: `svg::scrub` removes every external reference in the forms above, ending tags and comments where an HTML parser does and decoding character references before matching, and keeps every same-document `#fragment` reference. Proof: `cargo test -p living-docs-core --lib html::site::tests::scrub`.
- A2: no mix of three dangerous fragments leaves a reference that an HTML tokenizer reads, in SVG or in a label. Proof: `scrub_leaves_nothing_reaching_outside_in_any_short_mix_of_fragments`; a run over the 160,000 mixes of four found none either.
- A3: a drawn diagram keeps its bytes. Proof: the sites of five real bundles are the same before and after.
