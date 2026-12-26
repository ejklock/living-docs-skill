use super::*;

const RECORDS: [(&str, &str); 4] = [
    (
        "docs/adr/0001-a.md",
        "[b](0002-b.md), [b](./0002-b.md#why) and [itself](0001-a.md).",
    ),
    ("docs/adr/0002-b.md", "[a](../adr/0001-a.md)"),
    (
        "docs/issues/0001-c.md",
        "[b](/adr/0002-b.md), [gone](0009-z.md), [web](https://t.example/adr/0002-b.md)",
    ),
    ("docs/issues/0002-d.md", "```\n[b](../adr/0002-b.md)\n```"),
];

fn graph() -> LinkGraph {
    let records = RECORDS.iter().map(|(path, body)| (Path::new(*path), *body));
    LinkGraph::new(records, Path::new("docs"))
}

#[test]
fn a_record_lists_each_record_that_links_it_once_in_list_order() {
    assert_eq!(graph().inbound(1), [0, 2]);
}

#[test]
fn a_link_to_itself_or_inside_a_code_block_is_not_inbound() {
    assert_eq!(graph().inbound(0), [1]);
    assert!(graph().inbound(3).is_empty());
}

#[test]
fn a_link_names_the_record_it_resolves_to_from_its_own_file() {
    let graph = graph();
    assert_eq!(graph.target(2, "../adr/0001-a.md#x"), Some(0));
    assert_eq!(graph.target(2, "0001-a.md"), None);
    assert_eq!(graph.target(0, "https://t.example/x.md"), None);
}

#[test]
fn a_record_is_found_by_its_path_however_it_is_spelled() {
    let graph = graph();
    let spelled = Path::new("docs/adr/../issues/./0001-c.md");
    assert_eq!(graph.index_of(spelled), Some(2));
    assert_eq!(graph.index_of(Path::new("docs/adr/0003-x.md")), None);
}
