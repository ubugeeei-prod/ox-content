use super::{YouTubeEmbedOptions, extract_video_id, transform_youtube};

fn opts() -> YouTubeEmbedOptions {
    YouTubeEmbedOptions::default()
}

#[test]
fn wraps_bare_id_matching_characterization() {
    let html = transform_youtube(r#"<p><youtube id="dQw4w9WgXcQ"></youtube></p>"#, &opts());
    assert_eq!(
        html,
        r#"<p><div class="ox-youtube" style="aspect-ratio: 16/9;"><iframe src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ" title="YouTube video dQw4w9WgXcQ" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen loading="lazy"></iframe></div></p>"#
    );
}

#[test]
fn extracts_from_url_and_honours_title_and_start() {
    let html = transform_youtube(
        r#"<youtube url="https://youtu.be/dQw4w9WgXcQ" title="Demo" start="30"></youtube>"#,
        &opts(),
    );
    assert_eq!(
        html,
        r#"<div class="ox-youtube" style="aspect-ratio: 16/9;"><iframe src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=30" title="Demo" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin" allowfullscreen loading="lazy"></iframe></div>"#
    );
}

#[test]
fn honours_unquoted_zero_start() {
    let html = transform_youtube(r#"<youtube id="dQw4w9WgXcQ" start=0></youtube>"#, &opts());
    assert!(html.contains(r#"src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ?start=0""#));
}

#[test]
fn ignores_invalid_negative_fractional_overflow_and_hostile_start() {
    for start in [
        r#"start="-1""#,
        r#"start="30.5""#,
        r#"start="+30""#,
        r#"start="4294967296""#,
        r#"start="1e3""#,
        r#"start="javascript:alert(1)""#,
        r#"start="""#,
    ] {
        let input = format!(r#"<youtube id="dQw4w9WgXcQ" {start}></youtube>"#);
        let html = transform_youtube(&input, &opts());
        assert!(
            html.contains(r#"src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ""#),
            "{start} must drop the query string, got {html}"
        );
        assert!(!html.contains("start="), "{start} leaked into {html}");
    }
}

#[test]
fn first_start_wins_even_when_invalid() {
    let html =
        transform_youtube(r#"<youtube id="dQw4w9WgXcQ" start="-1" start="30"></youtube>"#, &opts());
    assert!(html.contains(r#"src="https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ""#));
    assert!(!html.contains("start="));
}

#[test]
fn regular_host_keeps_start_query() {
    let options = YouTubeEmbedOptions {
        privacy_enhanced: false,
        aspect_ratio: "16/9".to_string(),
        allow_fullscreen: true,
        lazy_load: true,
    };
    let html = transform_youtube(r#"<youtube id="dQw4w9WgXcQ" start="4190"></youtube>"#, &options);
    assert!(html.contains(r#"src="https://www.youtube.com/embed/dQw4w9WgXcQ?start=4190""#));
}

#[test]
fn passes_through_when_no_element() {
    let html = r#"<p>Plain prose with a <a href="/x">link</a> and no embeds.</p>"#;
    assert_eq!(transform_youtube(html, &opts()), html);
}

#[test]
fn extract_video_id_accepts_bare_ids_and_url_shapes() {
    assert_eq!(extract_video_id("dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
    assert_eq!(
        extract_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=30").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert_eq!(extract_video_id("https://youtu.be/dQw4w9WgXcQ").as_deref(), Some("dQw4w9WgXcQ"));
    assert_eq!(
        extract_video_id("https://www.youtube.com/embed/dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert_eq!(
        extract_video_id("https://www.youtube.com/v/dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
    assert_eq!(
        extract_video_id("https://www.youtube.com/shorts/dQw4w9WgXcQ").as_deref(),
        Some("dQw4w9WgXcQ")
    );
}

#[test]
fn extract_video_id_reads_v_wherever_it_sits_in_the_watch_query() {
    for url in [
        "https://www.youtube.com/watch?list=PLx&v=dQw4w9WgXcQ",
        "https://www.youtube.com/watch?app=desktop&v=dQw4w9WgXcQ&t=30",
        "https://m.youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
        "https://www.youtube.com/live/dQw4w9WgXcQ?si=abc",
    ] {
        assert_eq!(extract_video_id(url).as_deref(), Some("dQw4w9WgXcQ"), "{url}");
    }
    // A `v` that is only a suffix of another parameter is not the video.
    assert_eq!(extract_video_id("https://www.youtube.com/watch?nov=dQw4w9WgXcQ"), None);
    assert_eq!(extract_video_id("https://www.youtube.com/watch?list=PLx#v=dQw4w9WgXcQ"), None);
}

#[test]
fn legacy_urls_take_priority_over_live_urls() {
    for next in ["youtu.be/dQw4w9WgXcQ", "youtube.com/shorts/dQw4w9WgXcQ"] {
        let url = format!("https://youtube.com/live/abcdefghijk?next=https://{next}");
        assert_eq!(extract_video_id(&url).as_deref(), Some("dQw4w9WgXcQ"));
    }
}

#[test]
fn skips_rejected_watch_queries_without_missing_later_matches() {
    let mut input = "youtube.com/watch?x=&".repeat(10_000);
    assert_eq!(extract_video_id(&input), None);
    input.push_str("#ignored youtube.com/watch?list=PLx&v=dQw4w9WgXcQ");
    assert_eq!(extract_video_id(&input).as_deref(), Some("dQw4w9WgXcQ"));
}

#[test]
fn decodes_named_title_references_once() {
    let html = transform_youtube(
        r#"<youtube id="dQw4w9WgXcQ" title="A &copy; B &ngE; &#65; &amp;copy;" />"#,
        &opts(),
    );
    assert!(html.contains("title=\"A © B \u{2267}\u{338} A &#x26;copy;\""), "{html}");
}

#[test]
fn decodes_attribute_values_before_using_them() {
    let html = transform_youtube(
        r#"<youtube url="https://www.youtube.com/watch?list=PLx&amp;v=dQw4w9WgXcQ" title="Tom &amp; Jerry &quot;live&quot;"></youtube>"#,
        &opts(),
    );
    assert!(html.contains("/embed/dQw4w9WgXcQ\""), "{html}");
    assert!(html.contains(r#"title="Tom &#x26; Jerry &#x22;live&#x22;""#), "{html}");
}

#[test]
fn unquoted_url_attribute_keeps_its_slashes() {
    let html = transform_youtube("<youtube url=https://youtu.be/dQw4w9WgXcQ></youtube>", &opts());
    assert!(html.contains("/embed/dQw4w9WgXcQ\""), "{html}");
    let self_closing = transform_youtube("<youtube id=dQw4w9WgXcQ />", &opts());
    assert!(self_closing.contains("/embed/dQw4w9WgXcQ\""), "{self_closing}");
}

#[test]
fn extract_video_id_rejects_hostile_and_partial_inputs() {
    assert_eq!(extract_video_id(""), None);
    assert_eq!(extract_video_id("not-a-valid-id"), None);
    assert_eq!(extract_video_id("dQw4w9WgXc"), None);
    assert_eq!(extract_video_id("dQw4w9WgXcQQ"), None);
    assert_eq!(extract_video_id("javascript:alert(1)"), None);
    assert_eq!(extract_video_id("https://example.com/watch?v=dQw4w9WgXcQ"), None);
    assert_eq!(extract_video_id("https://YOUTUBE.COM/watch?v=dQw4w9WgXcQ"), None);
    assert_eq!(extract_video_id("<script>dQw4w9WgXcQ</script>"), None);
    assert_eq!(
        extract_video_id("https://youtube.com/shorts/abcdefghijk https://youtu.be/dQw4w9WgXcQ")
            .as_deref(),
        Some("dQw4w9WgXcQ")
    );
}

#[test]
fn leaves_element_untouched_when_id_invalid() {
    let html = r#"<youtube id="not-a-valid-id"></youtube>"#;
    assert_eq!(transform_youtube(html, &opts()), html);
}

#[test]
fn does_not_match_youtuber() {
    let html = r#"<youtuber id="dQw4w9WgXcQ"></youtuber>"#;
    assert_eq!(transform_youtube(html, &opts()), html);
}

#[test]
fn handles_self_closing() {
    let html = transform_youtube(r#"<youtube id="dQw4w9WgXcQ" />"#, &opts());
    assert!(html.starts_with(r#"<div class="ox-youtube""#));
    assert!(html.ends_with("></iframe></div>"));
}

#[test]
fn non_privacy_and_no_fullscreen_no_lazy() {
    let options = YouTubeEmbedOptions {
        privacy_enhanced: false,
        aspect_ratio: "4/3".to_string(),
        allow_fullscreen: false,
        lazy_load: false,
    };
    let html = transform_youtube(r#"<youtube id="dQw4w9WgXcQ"></youtube>"#, &options);
    assert_eq!(
        html,
        r#"<div class="ox-youtube" style="aspect-ratio: 4/3;"><iframe src="https://www.youtube.com/embed/dQw4w9WgXcQ" title="YouTube video dQw4w9WgXcQ" allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share" referrerpolicy="strict-origin-when-cross-origin"></iframe></div>"#
    );
}

#[test]
fn the_tag_is_matched_however_it_is_cased() {
    // Every other embed is authored PascalCase, and the docs spell this one
    // `<YouTube>` to match. HTML tag names are case-insensitive, so both have
    // to reach the same iframe.
    let lower = transform_youtube(r#"<youtube id="dQw4w9WgXcQ"></youtube>"#, &opts());
    let pascal = transform_youtube(r#"<YouTube id="dQw4w9WgXcQ"></YouTube>"#, &opts());
    let self_closing = transform_youtube(r#"<YouTube id="dQw4w9WgXcQ" />"#, &opts());

    assert!(lower.contains("ox-youtube"), "{lower}");
    assert_eq!(pascal, lower);
    assert_eq!(self_closing, lower);
}
