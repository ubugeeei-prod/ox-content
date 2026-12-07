//! Hydration timing declared on component imports.
//!
//! ```md
//! import Counter from "./Counter.vue" with { island: "visible" }
//! import Chart from "./Chart.vue" with { island: "media", media: "(min-width: 40em)" }
//! ```
//!
//! Every island rendered from such a binding carries `data-ox-load` (and
//! `data-ox-media`), which the islands runtime already reads. Imports without
//! the attribute keep the runtime default, eager hydration.

use ox_content_renderer::IslandLoad;
use rustc_hash::FxHashMap;

use crate::MdxImport;

const STRATEGIES: [&str; 4] = ["eager", "idle", "visible", "media"];

pub(super) fn island_loads(
    imports: &[MdxImport],
    errors: &mut Vec<String>,
) -> FxHashMap<String, IslandLoad> {
    let mut loads = FxHashMap::default();
    for import in imports {
        let Some(strategy) = import.attribute("island") else {
            continue;
        };
        if !STRATEGIES.contains(&strategy) {
            errors.push(format!(
                "Import of \"{}\": unknown island strategy \"{strategy}\"; expected one of eager, idle, visible, or media.",
                import.source
            ));
            continue;
        }
        let media = import.attribute("media").map(str::to_string);
        if strategy == "media" && media.is_none() {
            errors.push(format!(
                "Import of \"{}\": `island: \"media\"` needs a query, e.g. `with {{ island: \"media\", media: \"(min-width: 40em)\" }}`; it hydrates eagerly until one is given.",
                import.source
            ));
        }
        for specifier in &import.specifiers {
            loads.insert(
                specifier.local.clone(),
                IslandLoad { strategy: strategy.to_string(), media: media.clone() },
            );
        }
    }
    loads
}
