//! The scrub judged by an independent HTML tokenizer: what it returns is read
//! back the way a browser would, inside an SVG and inside the HTML of a label.

use super::*;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use std::cell::{Cell, RefCell};

/// Where the browser meets the markup, which changes how it reads `<style>`,
/// `<title>` and CDATA.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Within {
    Svg,
    Label,
}

/// Every attribute value and every piece of style text a browser would act on.
struct Reader {
    within: Within,
    in_style: Cell<bool>,
    acted_on: RefCell<Vec<String>>,
}

impl Reader {
    fn tag(&self, tag: &Tag) -> TokenSinkResult<()> {
        let opens = tag.kind == TagKind::StartTag;
        self.in_style.set(opens && &*tag.name == "style");
        if !opens {
            return TokenSinkResult::Continue;
        }
        let values = tag.attrs.iter().map(|attr| attr.value.to_string());
        self.acted_on.borrow_mut().extend(values);
        match (self.within, &*tag.name) {
            (Within::Label, "style") => TokenSinkResult::RawData(RawKind::Rawtext),
            (Within::Label, "title") => TokenSinkResult::RawData(RawKind::Rcdata),
            _ => TokenSinkResult::Continue,
        }
    }
}

impl TokenSink for Reader {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        match token {
            Token::TagToken(tag) => return self.tag(&tag),
            Token::CharacterTokens(text) if self.in_style.get() => {
                self.acted_on.borrow_mut().push(text.to_string());
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }

    fn adjusted_current_node_present_but_not_in_html_namespace(&self) -> bool {
        self.within == Within::Svg
    }
}

/// What a browser acts on when `markup` stands in a page, before a paragraph
/// whose title is `after`.
fn acted_on(markup: &str, within: Within) -> Vec<String> {
    let reader = Reader {
        within,
        in_style: Cell::new(false),
        acted_on: RefCell::default(),
    };
    let input = BufferQueue::default();
    input.push_back(format!("{markup}</div><p title=\"after\">").into());
    let tokenizer = Tokenizer::new(reader, TokenizerOpts::default());
    let _ = tokenizer.feed(&input);
    tokenizer.end();
    tokenizer.sink.acted_on.into_inner()
}

fn leaks(markup: &str) -> bool {
    [Within::Svg, Within::Label].into_iter().any(|within| {
        let values = acted_on(markup, within);
        values.iter().any(|value| value.contains("t.example"))
    })
}

fn assert_scrubbed(forms: &[&str]) {
    for form in forms {
        assert!(leaks(form), "{form} reaches outside on its own");
        let out = scrubbed(form);
        assert!(!leaks(&out), "{form} -> {out}");
        for within in [Within::Svg, Within::Label] {
            let values = acted_on(&out, within);
            assert!(values.iter().any(|v| v == "after"), "{form} -> {out}");
        }
    }
}

fn scrubbed(markup: &str) -> String {
    svg::scrub(markup, &Settings::default().theme.light)
}

#[test]
fn scrub_ends_a_tag_where_a_browser_does() {
    assert_scrubbed(&[
        "<p x'><img src=https://t.example/a>'>",
        "<p x\"y><img src=https://t.example/a>\">",
        "a < 'b <img src=https://t.example/a> '",
        "</ '><img src=https://t.example/a>'>",
        "<img src=https://t.example/a ",
    ]);
}

#[test]
fn scrub_ends_a_comment_or_declaration_where_a_browser_does() {
    assert_scrubbed(&[
        "<!-- a --!><img src=https://t.example/a><!-- -->",
        "<!--><img src=https://t.example/a>-->",
        "<!---><img src=https://t.example/a>-->",
        "<!x '><img src=https://t.example/a>'>",
        "<?x '><img src=https://t.example/a>'>",
        "<![CDATA[><img src=https://t.example/a>]]>",
    ]);
}

#[test]
fn scrub_reads_character_references_before_judging_a_value() {
    assert_scrubbed(&[
        "<rect fill=\"u&#114;l(https://t.example/a)\"/>",
        "<rect fill=\"u&#x72l(https://t.example/a)\"/>",
        "<rect fill=\"url&lpar;https://t.example/a)\"/>",
        "<rect fill=\"&#92;75 rl(https://t.example/a)\"/>",
        "<style>.a{background:u&#114;l(https://t.example/a)}</style>",
        "<a href=\"&#104;ttps://t.example/a\">x</a>",
    ]);
}

#[test]
fn scrub_removes_a_ping_and_keeps_the_link() {
    assert_scrubbed(&["<a href=\"#x\" ping=\"https://t.example/p\">x</a>"]);
    let out = scrubbed("<a href=\"#x\" ping=\"https://t.example/p\">x</a>");
    assert!(out.contains("href=\"#x\""), "{out}");
}

#[test]
fn scrub_leaves_no_markup_that_svg_and_html_read_differently() {
    assert_scrubbed(&[
        "<style><img src=https://t.example/a></style>",
        "<style/>@import 'https://t.example/s.css';</style>",
        "<style>a{}</stylex>@import 'https://t.example/s.css';</style>",
        "<title><p x=\"</title><img src=https://t.example/a>\"></title>",
    ]);
}

#[test]
fn scrub_keeps_labels_and_same_document_references_as_written() {
    for markup in [
        "<a href=\"&#35;x\">a &lt; b &#38; c</a>",
        "<text x=\"1\">1 < 2 'quoted' \"too\"</text>",
        "<path marker-end=\"url(&quot;#arrow&quot;)\" d='M0 0'/>",
        "<g class=a data-id=b ><rect width=\"1\"height=\"2\"/></g>",
    ] {
        assert_eq!(scrubbed(markup), markup);
    }
}

const LENGTH: u32 = 3;

/// Fragments that open, close or confuse a construct, with two that reach
/// outside where a browser reads them as markup or as a style rule.
const FRAGMENTS: [&str; 20] = [
    "<img src=https://t.example/a>",
    "@import 'https://t.example/s.css';",
    "<p x=",
    "'",
    "\"",
    ">",
    "<!--",
    "-->",
    "--!>",
    "<style>",
    "<style/>",
    "</style>",
    "</style",
    "<title>",
    "</title>",
    "<![CDATA[",
    "]]>",
    "<?",
    "</",
    " a/",
];

#[test]
fn scrub_leaves_nothing_reaching_outside_in_any_short_mix_of_fragments() {
    let count = FRAGMENTS.len();
    for mix in 0..count.pow(LENGTH) {
        let parts = (0..LENGTH).map(|at| FRAGMENTS[mix / count.pow(at) % count]);
        let markup: String = parts.collect();
        let out = scrubbed(&markup);
        assert!(!leaks(&out), "{markup} -> {out}");
    }
}
