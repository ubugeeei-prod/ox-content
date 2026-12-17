use super::*;

#[test]
fn boundary_contract() {
    // SAFETY: all non-null inputs borrow live slices, each result freed once.
    unsafe {
        for buf in [
            ox_content_parse(ptr::null(), 1, 0),
            ox_content_render([255].as_ptr(), 1, 0),
            ox_content_parse(ptr::null(), 0, RAW),
        ] {
            assert_eq!(buf.status, INVALID);
            ox_content_free(buf);
        }
        let buf = ox_content_render(ptr::null(), 0, 0);
        assert_eq!(buf.status, 0);
        assert_eq!(buf.len, 0);
        ox_content_free(buf);
        let input = "# 文\n\n<script>alert(1)</script>\n\nend\0here";
        for buf in [
            ox_content_parse(input.as_ptr(), input.len(), GFM),
            ox_content_render(input.as_ptr(), input.len(), GFM),
        ] {
            assert_eq!(buf.status, 0);
            let s = str::from_utf8(slice::from_raw_parts(buf.data, buf.len)).unwrap();
            assert!(s.contains('文') && s.contains("here"));
            assert!(s.contains("\"root\"") || (s.contains("<h1") && !s.contains("<script>")));
            ox_content_free(buf);
        }
    }
}
fn take(b: OxBuffer) -> String {
    assert_eq!(b.status, 0);
    // SAFETY: successful live allocation returned by the library, freed once.
    unsafe {
        let s = str::from_utf8(slice::from_raw_parts(b.data, b.len)).unwrap().to_owned();
        ox_content_free(b);
        s
    }
}

#[test]
fn edit_and_stream() {
    // SAFETY: live inputs and exclusive handles, returned allocations released once.
    unsafe {
        let s = "文体";
        let e = ox_content_editor_new(s.as_ptr(), s.len(), 0);
        assert!(!e.is_null());
        let mut html = take(ox_content_editor_html(e));
        assert_eq!(ox_content_editor_replace(e, 1, 2, ptr::null(), 0).replacement.status, INVALID);
        let patch = ox_content_editor_replace(e, 3, 6, "x".as_ptr(), 1);
        html.replace_range(patch.start..patch.end, &take(patch.replacement));
        assert_eq!(html, take(ox_content_editor_html(e)));
        assert_eq!(take(ox_content_editor_source(e)), "文x");
        let raw = "<script>oops</script>";
        take(ox_content_editor_replace(e, 0, 4, raw.as_ptr(), raw.len()).replacement);
        assert!(!take(ox_content_editor_html(e)).contains("<script>"));
        ox_content_editor_free(e);
        let stream = ox_content_stream_new(GFM);
        assert!(take(ox_content_stream_append(stream, s.as_ptr(), s.len(), 0)).contains("文"));
        assert!(take(ox_content_stream_append(stream, ptr::null(), 0, 1)).contains("文"));
        assert!(
            !take(ox_content_stream_append(stream, raw.as_ptr(), raw.len(), 1))
                .contains("<script>")
        );
        assert_eq!(ox_content_stream_reset(stream), 0);
        ox_content_stream_free(stream);
    }
}

#[test]
fn metadata_and_search() {
    // SAFETY: all pointers borrow live slices or matching handles during each call.
    unsafe {
        let s = "---\ntitle: Guide\n---\n## Hello";
        let result = take(ox_content_transform(s.as_ptr(), s.len(), GFM));
        assert!(result.contains("Guide") && result.contains("hello"));
        assert!(take(ox_content_prepare(s.as_ptr(), s.len())).contains("## Hello"));
        let docs = r##"[{"id":"guide","url":"/guide","source":"# Butterfly"}]"##;
        let index = ox_content_index_build(docs.as_ptr(), docs.len(), GFM);
        let json = take(ox_content_index_json(index));
        ox_content_index_free(index);
        let index = ox_content_index_load(json.as_ptr(), json.len());
        assert!(take(ox_content_search(index, "butt".as_ptr(), 4, 1, 1)).contains("/guide"));
        assert_eq!(take(ox_content_search(index, "butt".as_ptr(), 4, 0, 1)), "[]");
        ox_content_index_free(index);
        assert!(ox_content_index_load(ptr::null(), 0).is_null());
    }
}
