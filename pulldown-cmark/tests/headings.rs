use pulldown_cmark::{Event, Parser, Tag, TagEnd};

#[test]
fn deep_atx_headings_keep_their_level() {
    let mut start_levels = Vec::new();
    let mut end_levels = Vec::new();

    for event in Parser::new("####### seven\n########## ten\n") {
        match event {
            Event::Start(Tag::Heading { level, .. }) => start_levels.push(level.get()),
            Event::End(TagEnd::Heading(level)) => end_levels.push(level.get()),
            _ => {}
        }
    }

    assert_eq!(start_levels, [7, 10]);
    assert_eq!(end_levels, [7, 10]);
}

#[cfg(feature = "html")]
#[test]
fn deep_atx_headings_fall_back_to_h6_in_html() {
    let mut output = String::new();
    pulldown_cmark::html::push_html(&mut output, Parser::new("####### seven\n########## ten\n"));

    assert_eq!(output, "<h6>seven</h6>\n<h6>ten</h6>\n");
}
