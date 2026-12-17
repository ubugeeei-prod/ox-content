#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use gpui::{AppContext, WindowOptions};
    use ox_content_gpui::{Markdown, MarkdownView};
    let source = std::env::args()
        .nth(1)
        .map(std::fs::read_to_string)
        .transpose()?
        .unwrap_or_else(|| include_str!("../../../README.md").to_owned());
    let document = Markdown::parse(&source)?;
    gpui_platform::application().run(move |cx| {
        if let Err(error) = cx
            .open_window(WindowOptions::default(), |_, cx| cx.new(|_| MarkdownView::new(document)))
        {
            eprintln!("Failed to open Markdown view: {error}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn main() {}
